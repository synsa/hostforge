use std::io::Write;
use std::path::Path;

use crate::hosts::parser::HostEntry;
use crate::AppError;

pub struct ProfileBlock<'a> {
    pub name: &'a str,
    pub id: &'a str,
    pub entries: &'a [HostEntry],
}

pub fn write_hosts_file(
    path: &Path,
    system_entries: &[HostEntry],
    profile_blocks: &[ProfileBlock<'_>],
) -> Result<(), AppError> {
    let mut content = String::new();

    for entry in system_entries {
        content.push_str(&entry.raw_line);
        content.push('\n');
    }

    for block in profile_blocks {
        content.push_str(&format!(
            "# HostForge: BEGIN {} [id:{}]\n",
            block.name, block.id
        ));
        for entry in block.entries {
            content.push_str(&entry.raw_line);
            content.push('\n');
        }
        content.push_str(&format!("# HostForge: END {}\n", block.name));
    }

    write_atomic(path, content.as_bytes())
}

fn write_atomic(path: &Path, data: &[u8]) -> Result<(), AppError> {
    let dir = path.parent().ok_or_else(|| {
        AppError::Io("hosts file has no parent directory".to_string())
    })?;

    let tmp_path = dir.join(".hostforge_tmp");

    {
        let mut f = std::fs::File::create(&tmp_path)
            .map_err(|e| AppError::Io(format!("Failed to create temp file: {e}")))?;
        f.write_all(data)
            .map_err(|e| AppError::Io(format!("Failed to write temp file: {e}")))?;
        f.flush()
            .map_err(|e| AppError::Io(format!("Failed to flush temp file: {e}")))?;
    }

    std::fs::rename(&tmp_path, path)
        .map_err(|e| AppError::Io(format!("Failed to rename temp file to hosts: {e}")))?;

    Ok(())
}
