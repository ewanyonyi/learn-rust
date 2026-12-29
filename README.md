# learn-rust

A Cargo workspace for learning Rust through small, topic-focused packages.

## Workspace Structure

```text
learn-rust/
├── Cargo.toml             # Workspace manifest
├── Cargo.lock             # Shared lockfile for all workspace members
└── data_types_strings/    # Example topic package
    ├── Cargo.toml
    └── src/
        └── main.rs
```

## Creating a New Package

Run all commands from the workspace root (`learn-rust/`).

### 1. Generate the package

Create a new binary package using `cargo new`:

```bash
cargo new data_types_strings
```

For example, to add a new topic:

```bash
cargo new collections_demo
```

> Tip: Add `--lib` if you want a library crate instead of a binary crate (`cargo new --lib my_lib`).

### 2. Verify it is listed in the workspace `Cargo.toml`

Modern versions of Cargo automatically add new packages to `workspace.members` in the root `Cargo.toml`. Open `Cargo.toml` and verify your package is listed (or add it manually if needed):

```toml
[workspace]
resolver = "2"
members = [
    "data_types_strings",
    "collections_demo",
]
```

### 3. Run the new package

Use `-p` (`--package`) to run a specific package from the workspace root:

```bash
cargo run -p data_types_strings
```

## Common Workspace Commands

| Action | Command |
| :--- | :--- |
| Run a specific package | `cargo run -p <package_name>` |
| Check all packages for compile errors | `cargo check --workspace` |
| Build all packages | `cargo build --workspace` |
| Run tests for a specific package | `cargo test -p <package_name>` |
| Run tests for all packages | `cargo test --workspace` |
| Add a dependency to a package | `cargo add <crate> -p <package_name>` |
| Format all packages | `cargo fmt --all` |
| Lint all packages | `cargo clippy --workspace` |
