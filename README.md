# rush-sorter

A small CLI that sorts video rushes into folders by month.

Point it at a folder and it moves every `.mp4` file into a `YYYY-MM` subfolder
based on the file's creation date. Everything else is left untouched.

## Install

```bash
cargo install --path .
```

## Usage

```bash
rush-sorter <folder>
```

Example:

```bash
rush-sorter ~/osmo-pocket/DJI_001
```

Output:

"DJI_20251227103540_0255_D.MP4" → 2025-12
"DJI_20260125155434_0548_D.MP4" → 2026-01

## Behaviour

- Only `.mp4` files are moved (case-insensitive). Other files — `.wav`, `.lrf`,
  anything else — are ignored, never deleted.
- Destination folders are created inside the target folder, and reused if they
  already exist.
- A file is never overwritten: if a file with the same name already exists at
  the destination, it is skipped and reported on stderr.
- Non-recursive: only the top level of the given folder is read.
- Running it twice on the same folder is safe.

## Notes

Built with DJI Osmo Pocket footage in mind, but works with any `.mp4` files.

Uses the filesystem creation date, which requires a platform that reports it
(macOS does; some Linux filesystems don't).

This is a learning project — my first Rust program.