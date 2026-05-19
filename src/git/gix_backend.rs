use std::path::Path;
use std::sync::atomic::AtomicBool;

use gix::progress::Discard;
use secrecy::ExposeSecret;

use crate::error::{HitokotoError, Result};
use crate::git::ssh_env::SshCommandGuard;
use crate::git::{GitAuth, GitClient, GitSignature};

#[derive(Debug, Default)]
pub struct GixGitClient;

impl GitClient for GixGitClient {
    fn clone_repo(&self, url: &str, dest: &Path, auth: &GitAuth) -> Result<()> {
        let _ssh = SshCommandGuard::apply(auth)?;
        let url = url_with_http_credentials(url, auth);

        let mut prepare = gix::prepare_clone(url.as_str(), dest)
            .map_err(|err| HitokotoError::Git(format!("prepare clone: {err}")))?;

        let interrupt = AtomicBool::new(false);
        let (mut checkout, _) = prepare
            .fetch_then_checkout(Discard, &interrupt)
            .map_err(|err| HitokotoError::Git(format!("fetch clone: {err}")))?;

        checkout
            .main_worktree(Discard, &interrupt)
            .map_err(|err| HitokotoError::Git(format!("checkout clone: {err}")))?;

        Ok(())
    }

    fn sync_hard_reset(&self, _workdir: &Path, _branch: &str, auth: &GitAuth) -> Result<()> {
        let _ssh = SshCommandGuard::apply(auth)?;
        // TODO(gix-spike): use gix-status + gix-worktree-state to perform a hard reset matching
        // Go's WorkTree.Reset(Mode: HardReset). Currently gix 0.66 lacks a one-call equivalent;
        // a future revision will either wire gix-index manually or fall back to git2 per the
        // degradation plan in the migration doc (Step 7).
        Err(HitokotoError::Git(
            "gix sync_hard_reset is not wired in this prototype".to_string(),
        ))
    }

    fn add_all_commit(
        &self,
        _workdir: &Path,
        _message: &str,
        _sig: &GitSignature,
    ) -> Result<gix::ObjectId> {
        // TODO(gix-spike): index.add_all equivalent.
        Err(HitokotoError::Git(
            "gix add-all commit is not wired in this prototype".to_string(),
        ))
    }

    fn annotated_tag(
        &self,
        _workdir: &Path,
        _tag: &str,
        _message: &str,
        _sig: &GitSignature,
    ) -> Result<gix::ObjectId> {
        // TODO(gix-spike): finalize annotated tag signature handling once add_all_commit lands.
        Err(HitokotoError::Git(
            "gix annotated tag is not wired in this prototype".to_string(),
        ))
    }

    fn push_commits_and_tags(&self, _workdir: &Path, auth: &GitAuth) -> Result<()> {
        let _ssh = SshCommandGuard::apply(auth)?;
        // TODO(gix-spike): two-step push (default refspec, then refs/tags/*:refs/tags/*).
        Err(HitokotoError::Git(
            "gix push transport is not wired in this prototype".to_string(),
        ))
    }
}

fn url_with_http_credentials(url: &str, auth: &GitAuth) -> String {
    let GitAuth::HttpBasic { username, password } = auth else {
        return url.to_string();
    };

    if let Some(rest) = url.strip_prefix("https://") {
        format!(
            "https://{}:{}@{}",
            percent_encode(username),
            percent_encode(password.expose_secret()),
            rest
        )
    } else {
        url.to_string()
    }
}

fn percent_encode(input: &str) -> String {
    input
        .bytes()
        .flat_map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                vec![byte as char]
            }
            _ => format!("%{byte:02X}").chars().collect(),
        })
        .collect()
}
