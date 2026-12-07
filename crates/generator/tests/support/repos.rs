use hitokoto_sentence_generator::git::{GitAuth, GitSignature};
use std::{
    path::{Path, PathBuf},
    process::Command,
};

pub fn git(path: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(path)
        .arg("-c")
        .arg("core.autocrlf=false")
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().into()
}
pub struct Repos {
    pub _dir: tempfile::TempDir,
    pub origin: PathBuf,
    pub seed: PathBuf,
    pub work: PathBuf,
    pub url: String,
    pub sig: GitSignature,
    pub auth: GitAuth,
}

impl Repos {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let origin = dir.path().join("origin.git");
        let seed = dir.path().join("seed");
        let work = dir.path().join("work");
        std::fs::create_dir(&origin).unwrap();
        std::fs::create_dir(&seed).unwrap();
        git(&origin, &["init", "--bare", "--initial-branch=master"]);
        git(&seed, &["init", "--initial-branch=master"]);
        git(&seed, &["config", "user.name", "Test Bot"]);
        git(&seed, &["config", "user.email", "test@example.invalid"]);
        git(&seed, &["config", "commit.gpgSign", "false"]);
        let url = url::Url::from_file_path(&origin).unwrap().to_string();
        git(&seed, &["remote", "add", "origin", &url]);
        Self {
            _dir: dir,
            origin,
            seed,
            work,
            url,
            sig: GitSignature {
                name: "Test Bot".into(),
                email: "test@example.invalid".into(),
            },
            auth: GitAuth::Ssh {
                user: "".into(),
                private_key: "".into(),
                passphrase: "".into(),
            },
        }
    }
    pub fn publish_initial(&self) {
        git(&self.seed, &["add", "-A"]);
        git(&self.seed, &["commit", "-m", "initial"]);
        git(&self.seed, &["push", "origin", "master"]);
    }
}
