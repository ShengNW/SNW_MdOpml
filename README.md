# SNW OPML -> Markdown (Rust)

A local Rust app with a browser UI:

- paste OPML text
- convert to Markdown `<details>/<summary>`
- one-click copy result

## Location

Project root: `D:\exe\SNW_\opml-md-tool`

## Keep dependencies inside D:\exe\SNW_

Use scripts in project root:

- `env.cmd`: sets `RUSTUP_HOME/CARGO_HOME/CARGO_TARGET_DIR` to `D:\exe\SNW_`
- `build.cmd`: `cargo build --release`
- `run.cmd`: `cargo run --release`

## Open UI

After `run.cmd`, open `http://127.0.0.1:7878`.
