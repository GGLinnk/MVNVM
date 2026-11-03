# Security

MVNVM runs in your user account and installs official Maven distributions from Maven Central.
It requires a current stable Rust toolchain to build.

Downloads use HTTPS and the published SHA-512 checksum.
The checksum comes from the same repository as the archive; it detects corruption but is not an independent signature.
Apache PGP verification is not implemented.

Treat the MVNVM executable, its storage directory, your JDK, and your shell environment as trusted.
Do not make `MVNVM_HOME` writable by other users or run MVNVM as an administrator.
Installed Maven files are not rehashed on each invocation.

Project pins must be regular files of at most 128 bytes.
They select an installed version and never trigger a download automatically.
ZIP extraction rejects unsafe paths and symlinks, checks actual extracted sizes, and strips special permission bits.

Running Maven can execute code from a project, its plugins, and its configuration.
MVNVM is not a sandbox for untrusted builds.

CI checks locked dependencies against RustSec and pins external actions to commit SHAs.
Release archives have SHA-256 checksums; independent signatures and build attestations are not implemented.

If you find a vulnerability, use GitHub private vulnerability reporting when available, or contact the repository owner privately before publishing exploit details.
See [the review](docs/SECURITY_REVIEW.md) for the assessed scope, findings, and verification limits.
