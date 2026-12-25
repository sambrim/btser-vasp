# btser-vasp

A combined Rust utility that merges two tools into one recursive pipeline:

1. **btser** — *Bulk TV Show Episode Renamer.* Detects season/episode numbers
   in video filenames (e.g. `S01E10`, `1x10`, `Season 1 Episode 10`) and
   renames each file to a clean, zero-padded `sXXeYY.ext` form.
2. **vasp** — *Video Audio Stream Processor.* For each video it probes the
   audio streams with `ffprobe`, selects the best English track, and uses
   `ffmpeg` to copy the video losslessly while re-encoding that track to
   stereo AAC (192 kbps, 48 kHz) and stripping global metadata and chapters.

The program runs **btser first**; only once renaming is finished does it run
**vasp**. Both phases work **recursively**: run the tool in a folder and it
affects every file within that folder and all sub-folders beneath it.

---

## Prerequisites

* **Rust** (edition 2024 toolchain).
* **FFmpeg & FFprobe** — required by phase 2 (vasp); must be on your `PATH`.

## Build

```bash
cargo build --release
```

The binary is produced at `target/release/btser-vasp`.

## Usage

```bash
# Process the current directory, recursively.
btser-vasp

# Or point it at a specific directory.
btser-vasp /path/to/videos
```

### Supported extensions

* **btser (renaming):** `mkv`, `mp4`, `avi`, `mov`, `wmv`, `m4v`, `ts`,
  `m2ts`, `webm`, `flv`
* **vasp (ffmpeg processing):** `mp4`, `mkv`, `avi`, `mov`, `m4v`, `webm`

## Notes & safety

* Renaming never overwrites: if the target `sXXeYY.ext` already exists in the
  same folder, that file is skipped.
* vasp writes to a `temp_*` file and only replaces the original on success,
  cleaning up the temp file if anything fails. Those `temp_*` files are
  ignored if they are encountered during the scan.
* Symlinks are not followed, so the recursive walk cannot loop.

---

## Credits

Combines [btser](https://github.com/sambrim/btser) and
[vasp-rust](https://github.com/sambrim/vasp-rust).
