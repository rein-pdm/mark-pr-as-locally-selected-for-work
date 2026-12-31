# mark-pr-as-locally-selected-for-work

It prints the path of the pick file for the given targets. It is the pick file of the rein pr-pick program. It replaces that program's `scripts/pick-file.sh`.

## Usage

```sh
mark-pr-as-locally-selected-for-work tupe12334
```

The file name is the POSIX `cksum` of the targets, one per line. Runs on other targets do not overwrite each other's pick. The tool creates the state folder.

Exit codes: `2` for no arguments.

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
