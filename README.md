# sha256-stream

Hash a file with SHA-256 while keeping memory use flat. Input is read in
fixed-size chunks, which is handy when the file is a multi-gigabyte CSV
export that should not be loaded whole.

```
$ sha256-stream exports/orders-2024.csv
9f2c0b1d6f0e4a7d3c5b8e2f1a4d6c9b0e3f5a7c2d4b6e8f0a1c3d5e7b9f1a3c  exports/orders-2024.csv
```

## Install

```
cargo build --release
./target/release/sha256-stream --help
```

## Usage

```
sha256-stream [FILE] [--chunk N]
```

FILE defaults to `-`, which means standard input. The digest goes to stdout
and the file name follows it, matching the layout of `sha256sum` output.

Piping works the same way:

```
cat exports/orders-2024.csv | sha256-stream --chunk 131072
```

## Options

| Flag | Default | Meaning |
| --- | --- | --- |
| `--chunk N` | `65536` | Bytes read per `read` call. Must be greater than zero. |
| `-h`, `--help` | | Print the usage text and exit. |

## Exit codes

| Code | When |
| --- | --- |
| `0` | Digest printed. |
| `1` | The input could not be opened or read. |
| `2` | Arguments were rejected, for example an unknown flag. |

## How it works

`src/sha256.rs` holds a small SHA-256 implementation: a 64-byte block
buffer, the compression function, and the standard padding step. `update`
can be called as many times as needed, so the reader decides the chunk size.

`src/cli.rs` turns arguments into an `Options` struct, and `src/main.rs`
opens the file or stdin, feeds the hasher, and prints the hex digest.

## Development

```
cargo check --all-targets
cargo test
```

The unit tests live next to the code in `#[cfg(test)]` modules and cover the
empty input, `abc`, a chunked two-block message, and the argument parser.

## Limitations

- Not constant time, so do not use it for secrets handling.
- No recursive directory mode; pass one file or a pipe.
- Licensed under MIT, see `LICENSE`.
