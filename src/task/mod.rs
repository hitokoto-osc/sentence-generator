pub mod pipeline;

use std::collections::BTreeMap;
use std::time::Duration;

use tokio::time::sleep;
use vfs::VfsPath;

use crate::bundle::category::CategoryUnitCollection;
use crate::bundle::io::{read_category_list, read_category_sentences, read_version_json};
use crate::bundle::sentence::BundleSentenceCollection;
use crate::bundle::version::VersionData;
use crate::ctx::AppContext;
use crate::error::Result;

pub use pipeline::run_once;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskState {
    pub version: VersionData,
    pub categories: CategoryUnitCollection,
    pub sentences: BTreeMap<String, BundleSentenceCollection>,
    pub sentence_count: usize,
}

impl TaskState {
    pub fn load(workdir: &VfsPath) -> Result<Self> {
        let version_path = workdir.join("version.json")?;
        if !version_path.exists()? {
            return Ok(Self {
                version: VersionData::default_initial(),
                categories: Vec::new(),
                sentences: BTreeMap::new(),
                sentence_count: 0,
            });
        }

        let version = read_version_json(workdir)?;
        let categories = read_category_list(workdir, &version)?;
        let mut sentences = BTreeMap::new();
        let mut sentence_count = 0usize;

        for category in &categories {
            let collection = read_category_sentences(workdir, category)?;
            sentence_count += collection.len();
            sentences.insert(category.category.key.clone(), collection);
        }

        Ok(Self {
            version,
            categories,
            sentences,
            sentence_count,
        })
    }
}

pub async fn run_start_loop(ctx: &AppContext, interval: u64) -> Result<()> {
    let mut state = TaskState::load(&ctx.bundle_fs)?;
    let interval = Duration::from_secs(interval);

    loop {
        if let Err(err) = run_once(ctx, &mut state).await {
            tracing::error!(error = %err, "Task execution failed, will retry in next loop");
        }
        sleep(interval).await;
    }
}
