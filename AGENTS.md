# Verification
- Use `task check` on root Taskfile.yml before marking an edit complete,
- or use `cargo fmt --check && cargo clippy --all-targets -- -D warnings` if task isn't installed.

# Cross platform
- Any and all scripts/code MUST be cross-platform across windows, linux & macos.
- Use 'std::path::Path' / 'PathBuf' instead of hardcoded paths.
- Avoid OS-specific shell commands in tasks or tests (e.g., use `tar -xf` instead of `unzip` because of Windows)

# Tooling
- **Cargo:** Building, testing, linting and formatting.
- **Task:** Scripting and multi-step automation (`Taskfile.yml`)

# Repo map
- `<crate>/Cargo.toml` -> Config of cargo
- `<crate>/src/` -> src folder
- `<crate>/src/main.rs` -> main.rs (is what gets builded and binds everything)
- `<crate>/tests` -> tests (written in Rust according to what `cargo test` expects)
- NOTE: Update docs accordingly whenever changing src.
- `<crate>/docs` -> documentation (mirror of src repo explaining every part + README.md on every layer)
- `<crate>/README.md` -> README.md for specific crate


# Crates
lang -> the compiler
