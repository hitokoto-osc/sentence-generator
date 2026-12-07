#[path = "support/repos.rs"]
mod repos;
use hitokoto_sentence_generator::git::{GitCli, GitError};
use repos::{Repos, git};

#[tokio::test]
async fn clone_commit_tag_push_sync_and_recover() {
    let r = Repos::new();
    std::fs::write(r.seed.join("example.txt"), "initial").unwrap();
    r.publish_initial();
    let client = GitCli::try_new().await.unwrap();
    client
        .clone_repo(&r.url, &r.work, "master", &r.auth)
        .await
        .unwrap();
    std::fs::write(r.work.join("example.txt"), "changed").unwrap();
    assert!(
        client
            .release(&r.work, "master", "1.0.1", &r.sig, &r.auth)
            .await
            .unwrap()
    );
    assert_eq!(
        git(&r.origin, &["log", "-1", "--format=%s"]),
        "build: v1.0.1"
    );
    assert_eq!(
        git(&r.origin, &["log", "-1", "--format=%an <%ae>"]),
        "Test Bot <test@example.invalid>"
    );
    assert_eq!(git(&r.origin, &["cat-file", "-t", "v1.0.1"]), "tag");
    assert!(
        git(
            &r.origin,
            &[
                "for-each-ref",
                "--format=%(contents:subject)",
                "refs/tags/v1.0.1"
            ]
        )
        .contains("release v1.0.1")
    );
    assert!(!client.commit(&r.work, "nothing", &r.sig).await.unwrap());

    let hook = r.origin.join("hooks/pre-receive");
    std::fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    std::fs::write(r.work.join("example.txt"), "retry").unwrap();
    assert!(matches!(
        client
            .release(&r.work, "master", "1.0.2", &r.sig, &r.auth)
            .await,
        Err(GitError::Command { op: "push", .. })
    ));
    assert_eq!(git(&r.origin, &["tag", "--list"]), "v1.0.1");
    assert!(git(&r.work, &["tag", "--list"]).contains("v1.0.2"));
    std::fs::remove_file(hook).unwrap();
    std::fs::write(r.work.join("untracked"), "leftover").unwrap();
    client.sync(&r.work, "master", &r.auth).await.unwrap();
    assert_eq!(git(&r.work, &["tag", "--list"]), "v1.0.1");
    assert_eq!(
        std::fs::read_to_string(r.work.join("example.txt")).unwrap(),
        "changed"
    );
    assert!(!r.work.join("untracked").exists());
    std::fs::write(r.work.join("example.txt"), "retry").unwrap();
    assert!(
        client
            .release(&r.work, "master", "1.0.2", &r.sig, &r.auth)
            .await
            .unwrap()
    );
    assert_eq!(
        git(&r.origin, &["log", "-1", "--format=%s"]),
        "build: v1.0.2"
    );
    assert_eq!(git(&r.origin, &["tag", "--list"]), "v1.0.1\nv1.0.2");
}
