# MVNVM — Maven Version Manager

A small Rust CLI to download, install and switch between Apache Maven versions on Linux, macOS and Windows. Everything stays in your user account; no administrator privileges or symlinks required.

## Install MVNVM

Build from source with a current stable Rust toolchain:

```sh
cargo install --path . --locked
```

You need a JDK compatible with the Maven version you select. MVNVM manages Maven, not Java.

## Quick start

```sh
mvnvm list --remote
mvnvm install latest
mvnvm list
mvnvm use 3.9.9        # replace with the installed version you want
mvnvm init
```

`init` creates launchers and prints the directory to add to your **user PATH**. Place it before other Maven installations. It does not modify shell profiles, environment variables or the Windows registry automatically.

Bash/Zsh (`~/.bashrc` / `~/.zshrc`):

```sh
export PATH="$HOME/.local/maven/bin:$PATH"
```

Fish (`~/.config/fish/config.fish`):

```fish
fish_add_path "$HOME/.local/maven/bin"
```

PowerShell, for the current session:

```powershell
$env:Path = "$HOME\.local\maven\bin;$env:Path"
```

For persistence on Windows, add `%USERPROFILE%\.local\maven\bin` to your user PATH in Environment Variables, then reopen the terminal. Run `mvn -v` to check. MVNVM must remain at the executable path recorded by `init`; rerun `init` after moving it.

You can also skip PATH configuration entirely:

```sh
mvnvm exec -- -v
mvnvm exec -- clean verify
```

## Commands

| Command | Behavior |
| --- | --- |
| `list` | List installed versions; mark the user default |
| `list --remote` | List official Maven releases, including prereleases |
| `download <version\|latest>` | Download and verify a ZIP without installing |
| `install <version\|latest>` | Download, verify, then install; existing installs are preserved |
| `use <version>` | Set your default across projects without a pin |
| `use` | Set the effective project version as your user default |
| `pin <version>` | Write `.maven-version` in the current directory |
| `current` | Print the effective version |
| `uninstall <version>` | Remove an install; refuse to remove the user default |
| `exec -- <args…>` | Run Maven and forward its exit code |
| `init` | Generate `mvn` and `mvnDebug` launchers |
| `doctor` | Show storage, selection and PATH information |

A version must be installed before `use` or `pin`. `latest` resolves to the numerically newest stable release; prereleases require an explicit version. Resolution is not repeated during Maven execution.

## Project versions

```sh
mvnvm install 3.9.9
mvnvm pin 3.9.9
mvn -v
```

Commit `.maven-version` to your project. Launchers search the current directory and then its parents; the nearest pin wins over the user default. A missing installation or invalid pin produces an error instead of silently using another version. Pins work on each invocation, without shell hooks.

Uninstall does not search your disk for project pins. A project pinned to a removed version will ask you to reinstall it.

## Storage

```text
~/.local/maven/
  downloads/    Verified binary ZIPs
  versions/     One directory per installed version
  bin/          Maven launchers
  default       Selected user default
```

On Windows this is `%USERPROFILE%\.local\maven`. Override with the `MVNVM_HOME` environment variable or `--home /absolute/path`; the CLI option takes priority. All Maven downloads and installs remain under that root. Maven's own dependency cache remains managed by Maven (normally `~/.m2`).

## Download integrity and installation

Downloads come exclusively from Maven Central over HTTPS. Each ZIP is checked against its official SHA-512 checksum, including on cache reuse. Partial downloads use temporary files; extraction is staged before the installation is moved into place. Archive paths, symlinks and size limits are checked before extraction. Concurrent writes are rejected through a storage lock.

Checksums detect corruption; this version does not perform Apache PGP signature verification. Network operations use standard proxy environment variables. No Maven or Java code runs during installation.

## Platforms and development

Maven distributions are Java-based and architecture independent. The CLI targets Linux, macOS and Windows; CI tests native x86-64 Linux/Windows and ARM64 macOS. Release builds cover Linux x86-64/ARM64, macOS x86-64/ARM64, and Windows x86-64/ARM64. Other Rust-supported desktop targets can build from source. Unsupported operating systems are not covered.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
```

Tag `v<version>` matching `Cargo.toml` to run the release workflow. It packages native binaries and SHA-256 checksums into a GitHub release. This initial version deliberately supports user-level selection only.

MIT © Gabriel GRONDIN.
