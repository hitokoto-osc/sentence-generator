#[path = "support/bundle.rs"]
mod fixtures;
use fixtures::{category, sentence};
use hitokoto_sentence_generator::bundle::{BundleError, io, state::BundleState, version};
use vfs::{MemoryFS, VfsPath};

#[test]
fn bundle_roundtrip() {
    let root = VfsPath::new(MemoryFS::new());
    let categories = vec![category(1, "a", "Anime")];
    let mut version = version::initial();
    version::update_categories_record(&mut version, &categories, 123);
    version::step_patch(&mut version).unwrap();
    let state = BundleState {
        version,
        categories,
        sentences: [("a".into(), vec![sentence(1, "a", "hello <>&😀")])].into(),
    };
    state.write(&root).unwrap();
    assert_eq!(BundleState::load(&root).unwrap(), state);
    let text = root
        .join("sentences/a.json")
        .unwrap()
        .read_to_string()
        .unwrap();
    assert!(text.contains("hello \\u003c\\u003e\\u0026😀"));
    assert!(!text.ends_with('\n'));
}

#[test]
fn reject_path_traversal() {
    let root = VfsPath::new(MemoryFS::new());
    for path in [
        "../outside.json",
        "./../outside.json",
        "/outside.json",
        "..\\outside.json",
    ] {
        assert!(matches!(
            io::resolve_bundle_path(&root, path),
            Err(BundleError::Path { .. })
        ));
    }
}

#[cfg(unix)]
#[test]
fn physical_permissions_only_change_new_files() {
    use std::os::unix::fs::PermissionsExt as _;
    use vfs::PhysicalFS;
    let dir = tempfile::tempdir().unwrap();
    let root = VfsPath::new(PhysicalFS::new(dir.path()));
    let categories = vec![category(1, "a", "Anime")];
    let mut version = version::initial();
    version::update_categories_record(&mut version, &categories, 123);
    let state = BundleState {
        version,
        categories,
        sentences: [("a".into(), vec![sentence(1, "a", "hello")])].into(),
    };
    let old = dir.path().join("categories.json");
    std::fs::write(&old, b"[]").unwrap();
    std::fs::set_permissions(&old, std::fs::Permissions::from_mode(0o600)).unwrap();
    state.write_physical(&root, dir.path()).unwrap();
    assert_eq!(
        std::fs::metadata(old).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(
        std::fs::metadata(dir.path().join("sentences/a.json"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o644
    );
}
