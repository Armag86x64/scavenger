
# Scavenger

**Scavenger** is a fast command-line utility written in Rust for complete image anonymization and removal of hidden metadata (EXIF, GPS, XMP, IPTC, ICC profiles, and comments).

Unlike tools that edit metadata tags in place, Scavenger decodes images down to raw pixel buffers and re-encodes them from scratch—guaranteeing zero residual metadata while preserving the proper visual orientation of every photo.

---

## Features

* **Complete Metadata Stripping:** Removes GPS coordinates, camera make/model, serial numbers, timestamps, editing history, thumbnails, and color profiles.
* **Orientation Preservation:** Reads the `EXIF Orientation` tag and physically rotates/flips the pixel buffer before stripping metadata, preventing sideways or upside-down images.
* **Supported Formats:** `JPEG` (`jpg`, `jpeg`), `PNG`, `WebP`, `TIFF` (`tiff`, `tif`), `BMP`, `GIF`, `AVIF`.
* **Flexible File & Directory Processing:** Supports single files, batch directory processing, and recursive traversal with optional directory structure preservation.
* **Filename Anonymization (`--sn`):** Replaces original filenames (which often leak dates, times, or device prefixes) with random 16-character alphanumeric hashes.
* **Built-in Safety Guards:** Includes decompression bomb protection (image dimension and memory allocation limits) and prevents infinite loops if the output directory is nested inside the input directory.

---

## Installation & Build

Requires the [Rust](https://rust-lang.org) toolchain.

```bash
git clone https://github.com/Armag86x64/
cd scavenger
cargo build --release
```

The compiled binary will be located at:
`target/release/scavenger` (or `scavenger.exe` on Windows).

---

## Usage

```bash
scavenger [OPTIONS] <--input-dir <DIR> | --input-file <FILE>>
```

### Examples

**1. Clean a single image (saved to `./cleaned` by default):**
```bash
scavenger --input-file photo.jpg
```

**2. Clean all images in a directory and randomize filenames:**
```bash
scavenger --input-dir ./photos -o ./safe_photos --sn
```

**3. Recursively process a directory tree while preserving folder hierarchy:**
```bash
scavenger --input-dir ./archive -o ./cleaned_archive -r --rc
```

**4. Clean files and permanently delete the originals afterward:**
```bash
scavenger --input-dir ./temp_uploads --sn --del
```

---

## CLI Options

| Flag | Description |
| :--- | :--- |
| `--input-file <FILE>` | Path to a single image to clean (mutually exclusive with `--input-dir`). |
| `--input-dir <DIR>` | Path to a directory containing images (mutually exclusive with `--input-file`). |
| `-o, --output-dir <DIR>` | Destination directory for cleaned files (default: `cleaned`). |
| `-r, --recursive` | Recursively traverse nested subdirectories (requires `--input-dir`). |
| `--rc` | Preserve the nested directory structure in the output folder (requires `--input-dir` and `-r`). |
| `--sn` | Generate random 16-character alphanumeric names for processed files. |
| `--del` | **Delete original files** after successful processing. |
| `-h, --help` | Print help information. |
| `-V, --version` | Print version information. |

> **Warning:** The `--del` flag permanently removes source files from disk once the anonymized copy has been successfully written.

---

## Running Tests

```bash
cargo test
```

---

## License

MIT License
