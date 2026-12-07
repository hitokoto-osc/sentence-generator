use std::process::Command;

fn run(args: &[&str]) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_generator"))
        .args(args)
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn help_preserves_go_commands_and_global_flags() {
    let (status, help) = run(&["--help"]);
    assert_eq!(status, 0);
    for text in [
        "start", "clone", "sync", "release", "version", "--config", "-D", "--debug",
    ] {
        assert!(help.contains(text), "missing {text}");
    }
    let (status, help) = run(&["start", "--help"]);
    assert_eq!(status, 0);
    assert!(help.contains("--once"));
    assert!(help.contains("--no-push"));
    assert_eq!(run(&["start", "--no-push"]).0, 2);
}

#[test]
fn version_preserves_go_output_labels() {
    let (status, output) = run(&["version"]);
    assert_eq!(status, 0);
    for label in [
        "A lightweight and swift sentences sync and generator tool.",
        "Version:",
        "Build Time:",
        "Git Tag:",
        "Commit Time:",
        "Powered by:",
    ] {
        assert!(output.contains(label), "missing {label}");
    }
    let date = output
        .lines()
        .find_map(|line| line.strip_prefix("Build Time: "))
        .unwrap();
    assert!(date.ends_with('Z') && date.contains('T'));
}
