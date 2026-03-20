# duscan

`duscan` is a metadata-only disk usage scanner written in Rust. It scans one or more paths, reads directory entries and metadata, and emits AI-friendly tree text or stable JSON without reading file contents.

## Features

- Metadata-only scanning
- Multiple input paths
- Separate report depth and scan depth controls
- Exclude globs and default platform excludes
- Largest directories and optional top files
- Progress reporting with graceful `Ctrl+C` partial output
- `tree` and `json` output formats

## Usage

```bash
cargo run -- . --stdout --no-progress
```

```bash
cargo run -- ~/code ~/Downloads --format json --stdout --top-files 20 --scan-depth 5
```

```bash
cargo run -- . --output duscan_report.txt --exclude "**/target/**" --min-size 10mb
```

## Key Options

- `--depth <N>`: report display depth, default `4`
- `--scan-depth <N>`: real traversal depth limit
- `--top <N>`: keep top `N` child directories per level
- `--top-files <N>`: keep top `N` largest files
- `--min-size <SIZE>`: hide output nodes smaller than the threshold
- `--exclude <GLOB>`: repeatable exclusion rule
- `--threads <N>`: rayon worker count override
- `--throttle <MS>`: sleep after each directory
- `--no-progress`: disable progress output
- `--stdout`: write the report to standard output

## Output

Tree output includes scan status, timestamp, version, platform, echoed parameters, root summaries, directory tree, largest directories, largest files, and an error summary.

JSON output uses a stable top-level schema:

```json
{
  "meta": {},
  "roots": [],
  "largest_directories": [],
  "largest_files": [],
  "errors": {}
}
```

## Development

```bash
cargo fmt
cargo test
```
