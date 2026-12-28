use crate::scan::FileEntry;
use std::collections::HashMap;
use std::fs::File;
use std::io;
use std::path::Path;

pub(crate) fn group_by_size(files: &[FileEntry]) -> HashMap<u64, Vec<&Path>> {
    let mut result: HashMap<u64, Vec<&Path>> = HashMap::new();
    for file in files {
        result.entry(file.size).or_default().push(&file.path);
    }
    result
}

fn hash_file(path: &Path) -> io::Result<blake3::Hash> {
    let file = File::open(path)?;

    let mut hasher = blake3::Hasher::new();

    hasher.update_reader(file)?;

    Ok(hasher.finalize())
}

pub(crate) fn group_by_hash<'a>(files: &[&'a Path]) -> HashMap<blake3::Hash, Vec<&'a Path>> {
    let mut result: HashMap<blake3::Hash, Vec<&'a Path>> = HashMap::new();
    for file in files {
        match hash_file(file) {
            Ok(hash) => result.entry(hash).or_default().push(file),
            Err(e) => eprintln!("Create file {} hash error {e}", file.display()),
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::{fs, io};
    use tempfile::TempDir;

    #[test]
    fn group_by_size_test() {
        // arrange
        let files = vec![
            FileEntry {
                path: PathBuf::from("a.txt"),
                size: 6,
            },
            FileEntry {
                path: PathBuf::from("b.txt"),
                size: 6,
            },
            FileEntry {
                path: PathBuf::from("d.txt"),
                size: 7,
            },
        ];

        // act
        let groups = group_by_size(&files);

        // assert
        assert_eq!(groups[&6].len(), 2);
        assert_eq!(groups[&7].len(), 1);
    }

    #[test]
    fn group_by_hash_test() {
        // arrange
        let tmp_dir = TempDir::new().unwrap();

        let paths = [
            create_test_file(&tmp_dir, "test01.txt", "This is test").unwrap(),
            create_test_file(&tmp_dir, "test02.txt", "This is test").unwrap(),
            create_test_file(&tmp_dir, "test03.txt", "This is test").unwrap(),
            create_test_file(&tmp_dir, "test04.txt", "This is test but different content").unwrap(),
            create_test_file(&tmp_dir, "test05.txt", "This is test but different again").unwrap(),
        ];

        let files: Vec<&Path> = paths.iter().map(PathBuf::as_path).collect();

        // act
        let groups = group_by_hash(&files);

        // assert
        assert_eq!(groups.len(), 3);

        let same = &groups[&blake3::hash(b"This is test")];
        assert_eq!(same.len(), 3);
        assert!(same.contains(&files[0]));
        assert!(same.contains(&files[1]));
        assert!(same.contains(&files[2]));
    }

    fn create_test_file(
        tmp_dir: &TempDir,
        file_name: &str,
        file_data: &str,
    ) -> io::Result<PathBuf> {
        let file_path = tmp_dir.path().join(file_name);
        fs::write(&file_path, file_data)?;

        Ok(file_path)
    }
}
