use std::{path::Path, process::Output};

use snafu::ResultExt as _;
use tokio::process::Command;

use super::{GitAuth, GitError, GitSignature, SpawnSnafu, auth::AuthEnvironment};

#[derive(Debug, Default, Clone, Copy)]
pub struct GitCli;

impl GitCli {
    pub async fn try_new() -> Result<Self, GitError> {
        let output = Self::run(None, None, None, "version", &["--version"]).await?;
        let text = String::from_utf8_lossy(&output.stdout);
        let mut parts = text
            .split_whitespace()
            .nth(2)
            .unwrap_or_default()
            .split('.');
        let major = parts
            .next()
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(0);
        let minor = parts
            .next()
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(0);
        if (major, minor) < (2, 31) {
            return Err(GitError::Version);
        }
        Ok(Self)
    }

    fn command(workdir: Option<&Path>, sig: Option<&GitSignature>) -> Command {
        let mut cmd = Command::new("git");
        // The database may opt into legacy TLS. Keep Git on its own TLS policy.
        cmd.env_remove("OPENSSL_CONF")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("LC_ALL", "C")
            .arg("-c")
            .arg("core.autocrlf=false")
            .arg("-c")
            .arg("commit.gpgSign=false")
            .arg("-c")
            .arg("tag.gpgSign=false");
        // Disable inherited debug tracing that could expose authentication headers.
        for key in [
            "GIT_TRACE",
            "GIT_TRACE_PACKET",
            "GIT_TRACE_CURL",
            "GIT_CURL_VERBOSE",
            "GIT_TRACE2",
            "GIT_TRACE2_EVENT",
            "GIT_TRACE2_PERF",
        ] {
            cmd.env_remove(key);
        }
        if let Some(path) = workdir {
            let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_owned());
            cmd.arg("-c")
                .arg(format!("safe.directory={}", absolute.display()))
                .arg("-C")
                .arg(path);
        }
        if let Some(sig) = sig {
            cmd.env("GIT_AUTHOR_NAME", &sig.name)
                .env("GIT_AUTHOR_EMAIL", &sig.email)
                .env("GIT_COMMITTER_NAME", &sig.name)
                .env("GIT_COMMITTER_EMAIL", &sig.email);
        }
        cmd
    }

    async fn execute(
        mut cmd: Command,
        auth: Option<&GitAuth>,
        op: &'static str,
    ) -> Result<(Output, AuthEnvironment), GitError> {
        let environment = AuthEnvironment::prepare(&mut cmd, auth)?;
        let output = cmd.output().await.context(SpawnSnafu { op })?;
        Ok((output, environment))
    }

    fn checked(
        output: Output,
        env: &AuthEnvironment,
        op: &'static str,
    ) -> Result<Output, GitError> {
        if output.status.success() {
            Ok(output)
        } else {
            Err(GitError::Command {
                op,
                status: output.status.code(),
                stderr: env.redact(&output.stderr),
            })
        }
    }

    async fn run(
        workdir: Option<&Path>,
        auth: Option<&GitAuth>,
        sig: Option<&GitSignature>,
        op: &'static str,
        args: &[&str],
    ) -> Result<Output, GitError> {
        let mut cmd = Self::command(workdir, sig);
        cmd.args(args);
        let (output, env) = Self::execute(cmd, auth, op).await?;
        Self::checked(output, &env, op)
    }

    fn validate_ref(name: &str) -> Result<(), GitError> {
        if name.is_empty()
            || name.starts_with('-')
            || name.contains(':')
            || name.contains(char::is_whitespace)
        {
            return Err(GitError::InvalidRef);
        }
        Ok(())
    }

    fn validate_url(uri: &str) -> Result<(), GitError> {
        if let Ok(url) = url::Url::parse(uri)
            && (url.password().is_some()
                || (matches!(url.scheme(), "http" | "https")
                    && (!url.username().is_empty() || url.query().is_some())))
        {
            return Err(GitError::CredentialsInUrl);
        }
        Ok(())
    }

    async fn validate_origin(workdir: &Path, push: bool) -> Result<(), GitError> {
        let args: &[&str] = if push {
            &["remote", "get-url", "--push", "origin"]
        } else {
            &["remote", "get-url", "origin"]
        };
        let output = Self::run(Some(workdir), None, None, "remote", args).await?;
        Self::validate_url(String::from_utf8_lossy(&output.stdout).trim())
    }

    pub async fn clone_repo(
        &self,
        uri: &str,
        dest: &Path,
        branch: &str,
        auth: &GitAuth,
    ) -> Result<(), GitError> {
        Self::validate_url(uri)?;
        Self::validate_ref(branch)?;
        let mut cmd = Self::command(None, None);
        cmd.args(["clone", "--branch", branch, "--", uri]).arg(dest);
        let (out, env) = Self::execute(cmd, Some(auth), "clone").await?;
        Self::checked(out, &env, "clone")?;
        Ok(())
    }

    pub async fn sync(&self, workdir: &Path, branch: &str, auth: &GitAuth) -> Result<(), GitError> {
        Self::validate_ref(branch)?;
        Self::validate_origin(workdir, false).await?;
        Self::run(
            Some(workdir),
            Some(auth),
            None,
            "fetch",
            &["fetch", "--prune", "--prune-tags", "--tags", "origin"],
        )
        .await?;
        Self::run(
            Some(workdir),
            None,
            None,
            "reset",
            &["reset", "--hard", &format!("origin/{branch}")],
        )
        .await?;
        Self::run(Some(workdir), None, None, "clean", &["clean", "-fd"]).await?;
        Ok(())
    }

    pub async fn commit(
        &self,
        workdir: &Path,
        message: &str,
        sig: &GitSignature,
    ) -> Result<bool, GitError> {
        Self::run(Some(workdir), None, None, "add", &["add", "-A"]).await?;
        let mut cmd = Self::command(Some(workdir), None);
        cmd.args(["diff", "--cached", "--quiet"]);
        let (output, env) = Self::execute(cmd, None, "diff").await?;
        match output.status.code() {
            Some(0) => Ok(false),
            Some(1) => {
                Self::run(
                    Some(workdir),
                    None,
                    Some(sig),
                    "commit",
                    &["commit", "-m", message],
                )
                .await?;
                Ok(true)
            }
            _ => Self::checked(output, &env, "diff").map(|_| false),
        }
    }

    pub async fn tag(
        &self,
        workdir: &Path,
        tag: &str,
        message: &str,
        sig: &GitSignature,
    ) -> Result<(), GitError> {
        Self::validate_ref(tag)?;
        Self::run(
            Some(workdir),
            None,
            Some(sig),
            "tag",
            &["tag", "-a", tag, "-m", message],
        )
        .await?;
        Ok(())
    }

    pub async fn push(
        &self,
        workdir: &Path,
        branch: &str,
        tag: &str,
        auth: &GitAuth,
    ) -> Result<(), GitError> {
        Self::validate_ref(branch)?;
        Self::validate_ref(tag)?;
        Self::validate_origin(workdir, true).await?;
        Self::run(
            Some(workdir),
            Some(auth),
            None,
            "push",
            &[
                "push",
                "--atomic",
                "origin",
                &format!("HEAD:refs/heads/{branch}"),
                &format!("refs/tags/{tag}"),
            ],
        )
        .await?;
        Ok(())
    }

    pub async fn release(
        &self,
        workdir: &Path,
        branch: &str,
        version: &str,
        sig: &GitSignature,
        auth: &GitAuth,
    ) -> Result<bool, GitError> {
        if !self
            .commit(workdir, &format!("build: v{version}"), sig)
            .await?
        {
            return Ok(false);
        }
        let tag = format!("v{version}");
        self.tag(workdir, &tag, &format!("release v{version}"), sig)
            .await?;
        self.push(workdir, branch, &tag, auth).await?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::GitCli;

    #[test]
    fn git_does_not_inherit_database_openssl_config() {
        let command = GitCli::command(None, None);
        assert!(
            command
                .as_std()
                .get_envs()
                .any(|(key, value)| key == "OPENSSL_CONF" && value.is_none())
        );
    }
}
