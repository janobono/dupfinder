mod group;
mod scan;

use crate::group::group_by_hash;
use crate::group::group_by_size;
use crate::scan::FileEntry;
use crate::scan::walk;
use clap::Parser;
use rayon::prelude::*;
use std::path::Path;
use std::path::PathBuf;

/// Finds duplicate files in a folder
#[derive(Parser)]
#[command(version)]
struct Args {
    /// Folder to scan
    path: PathBuf,
    /// Enable skipping empty files (defaults to false)
    #[arg(long)]
    skip_empty: bool,
}

fn main() {
    let args = Args::parse();

    let mut files: Vec<FileEntry> = Vec::new();
    if let Err(e) = walk(Path::new(&args.path), &mut files) {
        eprintln!("Error reading directory {}: {e}", args.path.display());
        std::process::exit(1);
    }

    if args.skip_empty {
        files.retain(|file| file.size > 0);
    }

    let groups = group_by_size(&files);

    let hashed: Vec<_> = groups
        .par_iter()
        .filter(|(_, group_files)| group_files.len() > 1)
        .map(|(size, group_files)| (size, group_by_hash(group_files)))
        .collect();

    let mut total = 0;
    for (size, hash_groups) in &hashed {
        for (hash, hash_duplicates) in hash_groups {
            println!("Duplicates (size {size}, hash {hash}):");
            for hash_duplicate in hash_duplicates {
                println!("Duplicated file: {}", hash_duplicate.display());
            }
            total += hash_duplicates.len();
        }
    }
    println!("Total duplicates: {total}");
}
