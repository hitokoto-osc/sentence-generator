use std::ffi::OsString;
use std::io::Write;
use std::path::Path;

use secrecy::ExposeSecret;
use tempfile::NamedTempFile;

use crate::error::Result;
use crate::git::GitAuth;

pub struct SshCommandGuard {
    key_file: Option<NamedTempFile>,
    previous_command: Option<OsString>,
}

impl SshCommandGuard {
    pub fn apply(auth: &GitAuth) -> Result<Self> {
        let previous_command = std::env::var_os("GIT_SSH_COMMAND");

        let GitAuth::Ssh {
            private_key_pem: Some(private_key_pem),
            ..
        } = auth
        else {
            return Ok(Self {
                key_file: None,
                previous_command,
            });
        };

        let mut key_file = NamedTempFile::new()?;
        key_file.write_all(private_key_pem.expose_secret().as_bytes())?;
        key_file.flush()?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(key_file.path(), std::fs::Permissions::from_mode(0o600))?;
        }

        let command = format!(
            "ssh -i {} -o StrictHostKeyChecking=accept-new -o IdentitiesOnly=yes",
            shell_quote_path(key_file.path())
        );

        unsafe {
            std::env::set_var("GIT_SSH_COMMAND", command);
        }

        Ok(Self {
            key_file: Some(key_file),
            previous_command,
        })
    }
}

impl Drop for SshCommandGuard {
    fn drop(&mut self) {
        if let Some(previous) = &self.previous_command {
            unsafe {
                std::env::set_var("GIT_SSH_COMMAND", previous);
            }
        } else {
            unsafe {
                std::env::remove_var("GIT_SSH_COMMAND");
            }
        }

        let _ = self.key_file.take();
    }
}

fn shell_quote_path(path: &Path) -> String {
    let normalized = path.to_string_lossy().replace('\\', "/");
    format!("\"{}\"", normalized.replace('"', "\\\""))
}
