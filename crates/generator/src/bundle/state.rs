use std::collections::BTreeMap;

use hitokoto_bundle_schema::v1::{Categories, Sentences, VersionData};
use vfs::VfsPath;

use super::{Result, io, version};
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleState {
    pub version: VersionData,
    pub categories: Categories,
    pub sentences: BTreeMap<String, Sentences>,
}

impl BundleState {
    pub fn load(workdir: &VfsPath) -> Result<Self> {
        if !workdir.join("version.json")?.exists()? {
            return Ok(Self {
                version: version::initial(),
                categories: Vec::new(),
                sentences: BTreeMap::new(),
            });
        }
        let version = io::read_version_json(workdir)?;
        let categories = io::read_category_list(workdir, &version)?;
        let mut sentences = BTreeMap::new();
        for category in &categories {
            let path = io::resolve_bundle_path(workdir, &category.path)?;
            let collection = if path.exists()? {
                io::read_json(&path)?
            } else {
                Vec::new()
            };
            sentences.insert(category.key.clone(), collection);
        }
        Ok(Self {
            version,
            categories,
            sentences,
        })
    }
    /// Persist via VFS; normalize only newly created physical files on Unix.
    pub fn write_physical(&self, workdir: &VfsPath, root: &std::path::Path) -> Result<()> {
        #[cfg(unix)]
        let new_paths = {
            let mut paths = vec![
                "version.json".to_owned(),
                self.version.categories.path.clone(),
            ];
            paths.extend(
                self.sentences
                    .keys()
                    .map(|key| format!("./sentences/{key}.json")),
            );
            let mut new = Vec::new();
            for path in paths {
                if !io::resolve_bundle_path(workdir, &path)?.exists()? {
                    new.push(root.join(path.strip_prefix("./").unwrap_or(&path)));
                }
            }
            new
        };
        #[cfg(not(unix))]
        let _ = root;
        self.write(workdir)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            for path in new_paths {
                std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o644))?;
            }
        }
        Ok(())
    }

    pub fn write(&self, workdir: &VfsPath) -> Result<()> {
        io::write_version_json(workdir, &self.version)?;
        io::write_pretty_json(
            &io::resolve_bundle_path(workdir, &self.version.categories.path)?,
            &self.categories,
        )?;
        for (key, sentences) in &self.sentences {
            io::write_pretty_json(
                &io::resolve_bundle_path(workdir, &format!("./sentences/{key}.json"))?,
                sentences,
            )?;
        }
        Ok(())
    }
}
