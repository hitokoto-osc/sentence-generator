pub fn run() {
    println!(
        "A lightweight and swift sentences sync and generator tool. Powered by MoeTeam, a vivid Group.\n\
Version: {}\n\
Build Time: {}\n\
Git Tag: {}\n\
Commit Time: {}\n\
Powered by: rustc {} on {}({})",
        env!("CARGO_PKG_VERSION"),
        option_env!("BUILD_TIME").unwrap_or("unknown"),
        option_env!("GIT_TAG").unwrap_or("unknown"),
        option_env!("COMMIT_TIME").unwrap_or("unknown"),
        option_env!("RUSTC_VERSION").unwrap_or("unknown"),
        std::env::consts::OS,
        std::env::consts::ARCH,
    );
}
