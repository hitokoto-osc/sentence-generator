use std::{
    error::Error,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rustc-env=BUILD_TIME={}", build_time());
    println!(
        "cargo:rustc-env=GIT_TAG={}",
        git_output(&["describe", "--tags", "--always", "--dirty"])
            .unwrap_or_else(|| "unknown".to_string())
    );
    println!(
        "cargo:rustc-env=COMMIT_TIME={}",
        git_output(&["show", "-s", "--format=%cI", "HEAD"])
            .unwrap_or_else(|| "unknown".to_string())
    );
    println!(
        "cargo:rustc-env=RUSTC_VERSION={}",
        rustc_version().unwrap_or_else(|| "unknown".to_string())
    );
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=.git/HEAD");
    Ok(())
}

fn build_time() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs().to_string())
        .unwrap_or_else(|_| "unknown".to_string())
}

fn git_output(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let value = String::from_utf8(output.stdout).ok()?;
    let trimmed = value.trim().to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

fn rustc_version() -> Option<String> {
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let output = Command::new(rustc).arg("--version").output().ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout)
        .ok()
        .map(|s| s.trim().to_string())
}
