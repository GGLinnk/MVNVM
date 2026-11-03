# Workspace layout

The workspace follows [the project's Rust coding rules](https://github.com/GGLinnk/rust-coding-style-rules).

| Member | Responsibility |
| --- | --- |
| `apps/mvnvm` | Parse CLI arguments and environment settings, present results, and handle application errors |
| `crates/mvnvm-core` | Validate versions, download distributions, manage storage, and launch Maven |
| `xtask` | Build and package release artifacts |

Core modules own their types, errors, and constants.
The crate root assembles the public API through re-exports.
Platform-specific behavior stays with the module that owns it.
Unit tests sit beside their implementation; CLI integration tests live under `apps/mvnvm/tests`.

`cargo build` builds the application and its library from the workspace root.
`cargo xtask package` asks Cargo for the target executable and creates the release ZIP and checksum.
CI uses the same packaging entry point as local builds.
