//! Shared recursive directory walker.
//!
//! Collects every regular file under `root`, descending into every
//! sub-directory. Symlinks are deliberately not followed so the walk can never
//! get stuck in a cycle. Results are sorted for predictable ordering.

use std::fs;
use std::path::{Path, PathBuf};

/// Recursively collect every regular file under `root`.
///
/// The returned list is ordered so that, within each directory, entries are
/// visited alphabetically and a directory's own files come before the contents
/// of its sub-directories are appended.
pub fn collect_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    visit(root, &mut files);
    files
}

fn visit(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!("Failed to read directory {}: {}", dir.display(), e);
            return;
        }
    };

    // Collect and sort children for deterministic, predictable traversal.
    let mut children: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    children.sort();

    // Process files in this directory first, then recurse into sub-directories.
    let mut subdirs: Vec<PathBuf> = Vec::new();
    for path in children {
        // Use symlink_metadata so we classify (and skip) symlinks without
        // following them, avoiding infinite loops on cyclic links.
        match fs::symlink_metadata(&path) {
            Ok(meta) => {
                let file_type = meta.file_type();
                if file_type.is_dir() {
                    subdirs.push(path);
                } else if file_type.is_file() {
                    out.push(path);
                }
                // Symlinks and other special files are intentionally skipped.
            }
            Err(e) => eprintln!("Failed to inspect {}: {}", path.display(), e),
        }
    }

    for subdir in subdirs {
        visit(&subdir, out);
    }
}
