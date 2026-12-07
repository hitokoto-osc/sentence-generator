use std::io::Write as _;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use secrecy::{ExposeSecret as _, SecretString};
use snafu::ResultExt as _;
use tempfile::NamedTempFile;
use tokio::process::Command;

use super::{GitError, IdentityFileSnafu};
use crate::config::{Git, GitDriver};

#[derive(Debug, Clone)]
pub enum GitAuth {
    Ssh {
        user: String,
        private_key: SecretString,
        passphrase: SecretString,
    },
    Http {
        user: String,
        password: SecretString,
    },
}

impl From<&Git> for GitAuth {
    fn from(config: &Git) -> Self {
        match config.driver {
            GitDriver::Ssh => Self::Ssh {
                user: config.ssh.user.clone(),
                private_key: config.ssh.private_key.clone(),
                passphrase: config.ssh.password.clone(),
            },
            GitDriver::Http => Self::Http {
                user: config.http.user.clone(),
                password: config.http.password.clone(),
            },
        }
    }
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

pub(super) struct AuthEnvironment {
    _identity: Option<NamedTempFile>,
    redactions: Vec<SecretString>,
}

impl AuthEnvironment {
    pub(super) fn prepare(command: &mut Command, auth: Option<&GitAuth>) -> Result<Self, GitError> {
        let mut env = Self {
            _identity: None,
            redactions: Vec::new(),
        };
        match auth {
            Some(GitAuth::Ssh {
                user,
                private_key,
                passphrase,
            }) if !private_key.expose_secret().trim().is_empty() => {
                let key = ssh_key::PrivateKey::from_openssh(private_key.expose_secret().trim())
                    .map_err(|_| GitError::PrivateKey)?;
                let key = if key.is_encrypted() {
                    key.decrypt(passphrase.expose_secret())
                        .map_err(|_| GitError::PrivateKey)?
                } else {
                    key
                };
                let encoded = key
                    .to_openssh(ssh_key::LineEnding::LF)
                    .map_err(|_| GitError::PrivateKey)?;
                let mut file = NamedTempFile::new().context(IdentityFileSnafu)?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt as _;
                    file.as_file()
                        .set_permissions(std::fs::Permissions::from_mode(0o600))
                        .context(IdentityFileSnafu)?;
                }
                file.write_all(encoded.as_bytes())
                    .context(IdentityFileSnafu)?;
                file.flush().context(IdentityFileSnafu)?;
                let path = file.path().to_string_lossy().replace('\\', "/");
                let mut ssh = format!(
                    "ssh -i {} -o IdentitiesOnly=yes -o BatchMode=yes -o StrictHostKeyChecking=accept-new",
                    shell_quote(&path)
                );
                if !user.is_empty() {
                    ssh.push_str(&format!(" -l {}", shell_quote(user)));
                }
                command.env("GIT_SSH_COMMAND", ssh);
                env._identity = Some(file);
                env.redactions.push(private_key.clone());
                env.redactions.push(passphrase.clone());
            }
            Some(GitAuth::Http { user, password })
                if !user.is_empty() || !password.expose_secret().is_empty() =>
            {
                let encoded = STANDARD.encode(format!("{user}:{}", password.expose_secret()));
                command
                    .env("GIT_CONFIG_COUNT", "1")
                    .env("GIT_CONFIG_KEY_0", "http.extraHeader")
                    .env(
                        "GIT_CONFIG_VALUE_0",
                        format!("Authorization: Basic {encoded}"),
                    );
                env.redactions.push(SecretString::from(encoded));
                env.redactions.push(password.clone());
            }
            _ => {}
        }
        Ok(env)
    }

    pub(super) fn redact(&self, stderr: &[u8]) -> String {
        let mut text = String::from_utf8_lossy(stderr).into_owned();
        for secret in &self.redactions {
            let value = secret.expose_secret();
            if !value.is_empty() {
                text = text.replace(value, "[REDACTED]");
            }
        }
        text.chars().take(2048).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{AuthEnvironment, GitAuth};
    use secrecy::SecretString;
    use tokio::process::Command;

    #[test]
    fn http_auth_only_in_child_env() {
        let mut cmd = Command::new("git");
        let auth = GitAuth::Http {
            user: "test".into(),
            password: SecretString::from("synthetic-password"),
        };
        let env = AuthEnvironment::prepare(&mut cmd, Some(&auth)).unwrap();
        let args: Vec<_> = cmd.as_std().get_args().collect();
        assert!(args.is_empty());
        let vars: std::collections::HashMap<_, _> = cmd.as_std().get_envs().collect();
        assert_eq!(
            vars[std::ffi::OsStr::new("GIT_CONFIG_KEY_0")].unwrap(),
            "http.extraHeader"
        );
        assert_eq!(env.redact(b"synthetic-password"), "[REDACTED]");
    }
    #[test]
    fn encrypted_ssh_key_is_decrypted_and_scoped_to_command() {
        let mut rng = rand_core::OsRng;
        let key = ssh_key::PrivateKey::random(&mut rng, ssh_key::Algorithm::Ed25519).unwrap();
        let encrypted = key.encrypt(&mut rng, b"synthetic-passphrase").unwrap();
        let serialized = encrypted.to_openssh(ssh_key::LineEnding::LF).unwrap();
        let auth = GitAuth::Ssh {
            user: "git".into(),
            private_key: SecretString::from(serialized.to_string()),
            passphrase: SecretString::from("synthetic-passphrase"),
        };
        let mut cmd = Command::new("git");
        let env = AuthEnvironment::prepare(&mut cmd, Some(&auth)).unwrap();
        let file = env._identity.as_ref().unwrap();
        let path = file.path().to_owned();
        let contents = std::fs::read_to_string(&path).unwrap();
        let decoded = ssh_key::PrivateKey::from_openssh(contents).unwrap();
        assert!(!decoded.is_encrypted());
        assert_eq!(decoded.public_key(), key.public_key());
        let vars: std::collections::HashMap<_, _> = cmd.as_std().get_envs().collect();
        let ssh = vars[std::ffi::OsStr::new("GIT_SSH_COMMAND")]
            .unwrap()
            .to_string_lossy();
        assert!(ssh.contains("IdentitiesOnly=yes"));
        assert!(!ssh.contains("synthetic-passphrase"));
        assert!(cmd.as_std().get_args().next().is_none());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            assert_eq!(
                std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        drop(env);
        assert!(!path.exists());
    }
}
