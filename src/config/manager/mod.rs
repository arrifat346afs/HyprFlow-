use std::io;
use std::io::Write;
use tempfile::NamedTempFile;

use super::setup::hyprflow_dir;


pub fn write_config(
    filename: &str,
    content: &str,
) -> io::Result<()> {
    let directory = hyprflow_dir();
    let path = directory.join(filename);

    let mut file = NamedTempFile::new_in(&directory)?;

    file.write_all(content.as_bytes())?;

    file.persist(path).map_err(|e| e.error)?;

    Ok(())
}