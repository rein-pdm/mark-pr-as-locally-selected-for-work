# mark-pr-as-locally-selected-for-work

It prints the path of the pick file for the given targets. It is the pick file of the rein pr-pick program. It replaces that program's `scripts/pick-file.sh`.

## Usage

```sh
mark-pr-as-locally-selected-for-work [--run <id>] <owner|owner/repo>...
```

Key rules:

- Without `--run`: the file name is the POSIX `cksum` of the targets, one per line, in the given order.
- With `--run <id>`: the file name is the POSIX `cksum` of the line `run <id>`, then the targets sorted byte-wise, one per line. Targets in another order give the same file. A repeated target counts once, so it gives the same file too. Runs with other ids do not overwrite each other's pick.
- The run id must be non-empty, must not start with `-`, and must not contain whitespace.
- Each target must be non-empty and must not contain whitespace. `--run` must come first.
- Any other argument that starts with `-` is an error. This includes `--`, `--run=<id>`, and a repeated `--run`.
- The target and flag rules also apply without `--run`. Inputs they reject now exit `2`. Other inputs print the same path as before.
- An argument that is not valid UTF-8 is a usage error.

The tool creates the state folder.

Exit codes:

- `0`: the pick file path is printed.
- `1`: the state folder cannot be created.
- `2`: usage error. The reason and the usage line are printed to stderr.

## State

- `REIN_PROJECT_CLEANUP_STATE`: state folder. Default `~/.config/rein/project-cleanup`.

## Install

```sh
cargo install --git https://github.com/rein-pdm/mark-pr-as-locally-selected-for-work --locked
```

## Build and test

```sh
cargo build --release
cargo test
```

## License

PolyForm Shield 1.0.0. See [LICENSE](LICENSE).
