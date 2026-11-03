# MVNVM — Maven Version Manager

Download, install and switch Apache Maven versions on Linux, macOS and Windows.
Everything lives in your user account, with no administrator rights required.

## Install

You need a current stable Rust toolchain to build MVNVM and a compatible JDK to run Maven.

```sh
git clone https://github.com/GGLinnk/MVNVM.git
cd MVNVM
cargo install --path apps/mvnvm --locked
```

## Get started

```sh
mvnvm install 3.9.9
mvnvm use 3.9.9
mvnvm init
mvnvm alias  # optional: use mm as a shortcut for mvnvm
```

`init` creates the Maven launchers and prints the directory to add to your user PATH.
Place it before any existing Maven installation.
`init` also prints the command to install `mm`, which accepts the same arguments as `mvnvm`.
The shortcut uses the storage directory it was installed for; an explicit `--home` overrides it.

On Linux or macOS, add this to your Bash or Zsh profile:

```sh
export PATH="$HOME/.local/maven/bin:$PATH"
```

On Windows, add `%USERPROFILE%\.local\maven\bin` to your user PATH in Environment Variables.
For the current PowerShell session:

```powershell
$env:Path = "$HOME\.local\maven\bin;$env:Path"
```

Open a new terminal after changing your persistent PATH, then run `mvn -v`.
Rerun `mvnvm init` and `mvnvm alias` if you move the MVNVM executable.

You can also run Maven directly without configuring PATH:

```sh
mvnvm exec -- clean verify
```

## Commands

| Command | What it does |
| --- | --- |
| `list` | Show installed versions |
| `list --remote` | Show available releases |
| `download <version>` | Download and verify a ZIP |
| `install <version>` | Download and install Maven |
| `use <version>` | Select your default version |
| `pin <version>` | Set the current project's version |
| `current` | Show the effective version |
| `uninstall <version>` | Remove an installed version |
| `alias` | Install the `mm` shortcut |
| `doctor` | Show storage, selection and PATH details |

`download` and `install` also accept `latest` for the newest stable release.
Install a version before selecting or pinning it.
Switching takes effect on the next Maven invocation, while existing builds keep their version.

## Project versions

```sh
mvnvm pin 3.9.9
```

This writes `.maven-version` in the current directory; commit it with your project.
The nearest pin in the current directory or its parents takes priority over your default.
An invalid pin or missing installation produces an error.

## Storage

Maven downloads and installations stay under `~/.local/maven/` (`%USERPROFILE%\.local\maven` on Windows).

| Path | Contents |
| --- | --- |
| `downloads/` | Cached ZIPs |
| `versions/` | Installed versions |
| `bin/` | Maven launchers |
| `default` | Your selected version |

Override the storage directory with `MVNVM_HOME` or `--home /absolute/path`.
Maven manages its own dependency cache, normally in `~/.m2`.

## Security and development

Downloads use HTTPS and official SHA-512 checksums from Maven Central.
See the [security policy](SECURITY.md) and [review](docs/SECURITY_REVIEW.md) for protections and limitations.

```sh
cargo fmt --all --check
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-targets --all-features
```

Use `cargo xtask package --target x86_64-unknown-linux-gnu --tag v0.1.0` to build a release ZIP and checksum in `dist/`.
See [the workspace layout](docs/ARCHITECTURE.md) for the code structure.

The release workflow builds binaries for Linux, macOS and Windows on x86-64 and ARM64.
Push a tag matching the package version, such as `v0.1.0`, to publish a release.

MIT © Gabriel GRONDIN.
