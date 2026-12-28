use std::fs::DirEntry;
use std::path::{Path, PathBuf};
use std::{fs, io};

pub(crate) struct FileEntry {
    pub(crate) path: PathBuf,
    pub(crate) size: u64,
}

pub(crate) fn walk(dir: &Path, files: &mut Vec<FileEntry>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if let Err(e) = process_entry(&entry, files) {
            eprintln!("Error processing {}: {e}", entry.path().display());
        }
    }

    Ok(())
}

fn process_entry(entry: &DirEntry, files: &mut Vec<FileEntry>) -> io::Result<()> {
    let entry_type = entry.file_type()?;

    if entry_type.is_file() {
        files.push(FileEntry {
            path: entry.path(),
            size: file_size(entry)?,
        });
    } else if entry_type.is_dir() {
        walk(&entry.path(), files)?;
    }

    Ok(())
}

fn file_size(entry: &DirEntry) -> io::Result<u64> {
    Ok(entry.metadata()?.len())
}
