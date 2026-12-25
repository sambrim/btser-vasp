//! btser-vasp — a combined, recursive media preparation tool.
//!
//! It runs two phases, in order, over a target directory tree:
//!   1. btser — rename TV episode files to a clean `sXXeYY.ext` form.
//!   2. vasp  — normalize each video's audio with ffmpeg (best English track
//!              to stereo AAC, strip metadata/chapters, copy video losslessly).
//!
//! Both phases recurse into every sub-directory, so running the tool in a
//! folder affects all files within that folder and all folders beneath it.
//!
//! Usage:
//!   btser-vasp            # process the current directory (recursively)
//!   btser-vasp <PATH>     # process PATH instead (recursively)

mod btser;
mod vasp;
mod walk;

use std::path::PathBuf;
use std::process::exit;

fn main() {
    // Optional first argument is the directory to process; default ".".
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = match args.first() {
        Some(p) => PathBuf::from(p),
        None => PathBuf::from("."),
    };

    if !root.is_dir() {
        eprintln!("Error: {} is not a directory.", root.display());
        exit(1);
    }

    println!("Target directory (recursive): {}", root.display());

    // --- Phase 1: btser (rename episodes). Must finish before phase 2. ---
    println!("\n=== Phase 1: Renaming episodes (btser) ===");
    btser::run(&root);

    // --- Phase 2: vasp (process audio). Re-scans so it sees renamed files. ---
    println!("\n=== Phase 2: Processing audio streams (vasp) ===");
    vasp::run(&root);

    println!("\nAll phases complete.");
}
