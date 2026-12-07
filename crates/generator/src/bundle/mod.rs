pub mod diff;
pub mod io;
pub mod state;
pub mod version;

use snafu::Snafu;
#[derive(Debug, Snafu)]
pub enum BundleError {
    #[snafu(context(false), display("bundle filesystem: {source}"))]
    Vfs { source: vfs::VfsError },
    #[snafu(context(false), display("bundle I/O: {source}"))]
    Io { source: std::io::Error },
    #[snafu(context(false), display("bundle JSON: {source}"))]
    Json { source: serde_json::Error },
    #[snafu(context(false), display("invalid bundle version: {source}"))]
    Semver { source: semver::Error },
    #[snafu(display("bundle patch number overflow"))]
    VersionOverflow,
    #[snafu(display("unsupported bundle protocol {version}"))]
    Protocol { version: String },
    #[snafu(display("invalid bundle path {path}"))]
    Path { path: String },
}
pub type Result<T> = std::result::Result<T, BundleError>;
