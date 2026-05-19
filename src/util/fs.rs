use std::io::Write;

use serde::Serialize;
use vfs::VfsPath;

use crate::error::Result;

pub fn write_pretty_json<T>(path: &VfsPath, value: &T) -> Result<()>
where
    T: Serialize,
{
    let parent = path.parent();
    if !parent.is_root() {
        parent.create_dir_all()?;
    }

    let data = serde_json::to_vec_pretty(value)?;
    let mut file = path.create_file()?;
    file.write_all(&data)?;
    Ok(())
}
