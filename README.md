# dupfinder

Command line tool written in Rust. It finds files with the same content in a folder and all its subfolders. It only reads
files and never changes or deletes them.

## build

You need a stable [Rust toolchain](https://rustup.rs) with support for edition 2024.

```bash
cargo build --release
```

The binary is `target/release/dupfinder`.

## run

```bash
./target/release/dupfinder <PATH>
```

or, without building first:

```bash
cargo run --release -- <PATH>
```

| Argument          | Description                                      |
|:------------------|:-------------------------------------------------|
| `<PATH>`          | Folder to scan, required                         |
| `--skip-empty`    | Leave out empty files, included by default       |
| `-h`, `--help`    | Print help                                       |
| `-V`, `--version` | Print version                                    |

## example

```bash
dupfinder /tmp/dupsize --skip-empty
```

```text
Duplicates (size 6, hash 8e4c7c1b99dbfd50e7a95185fead5ee1448fa904a2fdd778eaf5f2dbfd629a99):
Duplicated file: /tmp/dupsize/sub/b.txt
Duplicated file: /tmp/dupsize/a.txt
Duplicates (size 6, hash 26e70f0a438787ee143979a9b519a4a330ea21e0a23d31fcb47051e70b8fe5ad):
Duplicated file: /tmp/dupsize/e.txt
Duplicated file: /tmp/dupsize/c.txt
Total duplicates: 4
```

Sizes are in bytes. The total counts every file in a group, including the original. The order of groups can change between
runs.

## how it works

1. Walk the folder and collect the path and size of every file.
2. Group the files by size. A file with a unique size cannot have a duplicate, so it is never read.
3. Hash the remaining files with [BLAKE3](https://github.com/BLAKE3-team/BLAKE3), several size groups in parallel.
4. Print every group of two or more files with the same hash.

Symbolic links are skipped. Hard links to the same file are reported as duplicates.

## errors

Files and folders that cannot be read are reported on stderr, and the scan continues.

| Exit code | Meaning                              |
|:----------|:-------------------------------------|
| 0         | The scan finished                    |
| 1         | The folder to scan could not be read |
| 2         | Invalid arguments                    |

## development

```bash
cargo fmt
cargo clippy --all-targets
cargo test
```
