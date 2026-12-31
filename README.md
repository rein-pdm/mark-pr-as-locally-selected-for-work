# mark-pr-as-locally-selected-for-work

It prints the path of the pick file for the given targets. It is the pick file of the rein pr-pick program. It replaces that program's `scripts/pick-file.sh`.

## Usage

```sh
mark-pr-as-locally-selected-for-work [--run <id>] <owner|owner/repo>...
```

Give `--run <id>` once, before the targets. Each run id gives its own pick file.

```sh
mark-pr-as-locally-selected-for-work --run a owner/repo owner/other
```

Exit codes:

- `0`: the pick file path is printed.
- `1`: the state folder cannot be created.
- `2`: usage error. The reason and the usage line are printed to stderr.

## State

- `REIN_PROJECT_CLEANUP_STATE`: state folder. Default `~/.config/rein/project-cleanup`. An empty value counts as unset. The tool creates the folder.
- The pick file name is `pick-<cksum>.json`, where `<cksum>` is the POSIX `cksum` of the input.
- Without `--run`, the input is the targets, one per line, in the given order. No sort, no dedupe.
- With `--run <id>`, the input is the line `run <id>`, then the targets sorted byte-wise, one per line. A repeated target counts once. Targets in another order give the same file.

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
