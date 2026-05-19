use hitokoto_sentence_generator::git::gix_backend::GixGitClient;
use hitokoto_sentence_generator::git::{GitAuth, GitClient, GitSignature};

#[test]
#[ignore = "requires a local bare repository and completed gix push/index spike"]
fn local_clone_commit_tag_push_flow_shape() {
    let _client: Box<dyn GitClient> = Box::new(GixGitClient);
    let _auth = GitAuth::Ssh {
        user: "git".to_string(),
        private_key_pem: None,
        passphrase: None,
    };
    let _signature = GitSignature {
        name: "Hitokoto Bot".to_string(),
        email: "bot@example.com".to_string(),
    };
}
