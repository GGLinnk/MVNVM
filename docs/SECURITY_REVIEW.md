# Security and correctness review

Date: 2026-11-03.
Baseline: `1b92be20f6a7cf8a111e9229ffc34af2c7d9b3c7`.

The review covered all application source, tests, locked dependencies, launchers, download and extraction paths, configuration reads, locks, and CI/release workflows.
Three independent review tracks covered launch behavior, archives/filesystem handling, and the supply chain.
Severity below reflects MVNVM's user-level threat model, not a claim that every issue is remotely exploitable.

## Findings and fixes

| Priority | Finding | Evidence and fix |
| --- | --- | --- |
| Medium | Archive extraction trusted attacker-controlled decompressed sizes. | A modified ZIP declared one byte but extracted 513 MiB, bypassing the 512 MiB cap. Extraction now bounds actual bytes, checks each entry's declared size, rejects portable-path aliases, and applies explicit permissions. |
| Medium | A project pin could block or exhaust memory before Maven started. | A FIFO blocked `current`; a symlink to `/dev/zero` exhausted a constrained process. Pin/default reads now require regular files and are limited to 128 bytes; Unix opens also use `O_NOFOLLOW` and `O_NONBLOCK`. |
| Medium | Launchers let MVNVM consume Maven arguments. | `mvn --help` displayed MVNVM help; `mvn --home ...` changed MVNVM's storage root. Both launchers now insert `--`; debug selection uses a separate explicit option. |
| Medium | Running Maven prevented selecting another default. | A sleeping Maven child held the global shared lock. Execution now holds a per-version lease; selection remains available and uninstall refuses an active version. |
| Medium | Case/path aliases could bypass default uninstall protection on case-insensitive filesystems. | The original guard compared raw strings and accepted trailing-dot qualifiers. Validation now rejects empty/trailing segments and noncanonical numeric cores; removal checks case-insensitive identity and canonical paths. |
| Low | Explicit storage overrides still evaluated automatic home discovery. | An eager fallback could fail despite an explicit `--home`. The fallback is now lazy. |
| Low | Maven exit status was narrowed to eight bits. | Windows exit codes above 255 became 1. Native exit codes are now retained; Unix signal termination maps to 128 plus the signal. |
| Hardening | CI used mutable action tags and retained checkout credentials. | Actions are pinned to verified upstream commits; checkout does not persist credentials. CI and releases include dependency audits; releases also require formatting, lint and tests. |

The ZIP reproduction assumes a malicious archive reaches extraction, such as through a compromised distribution source or trusted local storage.
It does not bypass the normal HTTPS and checksum checks.
The case-alias issue was inferred from filesystem semantics; regression coverage exercises rejection on native CI platforms.
No command-injection exploit was confirmed in modern Rust's implicit `.cmd` invocation.

## Dependency audit

The baseline lockfile matched six RustSec advisories across two crates.
Dependency matches do not establish that every affected API was reachable in this application.
The original symlink preflight already mitigated several ZIP extraction paths.

| Dependency | Baseline | Reviewed version | Advisories |
| --- | --- | --- | --- |
| quick-xml | 0.38.4 | 0.42.0 | [RUSTSEC-2026-0194](https://rustsec.org/advisories/RUSTSEC-2026-0194.html), [RUSTSEC-2026-0195](https://rustsec.org/advisories/RUSTSEC-2026-0195.html) |
| zip | 4.6.1 | 9.3.0 | [RUSTSEC-2026-0367](https://rustsec.org/advisories/RUSTSEC-2026-0367.html), [RUSTSEC-2026-0368](https://rustsec.org/advisories/RUSTSEC-2026-0368.html), [RUSTSEC-2026-0369](https://rustsec.org/advisories/RUSTSEC-2026-0369.html), [RUSTSEC-2026-0429](https://rustsec.org/advisories/RUSTSEC-2026-0429.html) |

Before the workspace refactor, `cargo audit --deny warnings` reported zero vulnerabilities and zero warnings across 205 locked dependencies.
The audit used cargo-audit 0.22.2 and RustSec database commit `263a4d951a0867d4bddc29dddd6d59427c78f9a7`, updated 2026-11-02.
The subsequent pure-Rust TLS migration has two narrowly scoped exceptions documented in [the TLS review](TLS.md); the audit still denies all other warnings.
Dependabot is configured for Cargo and GitHub Actions updates.

## Verification

Regression coverage includes forged ZIP sizes, traversal, Windows device names and path aliases, case-colliding entries, symlinks, stripped SUID/SGID bits, missing launchers, oversized pins, special-file pins, argument forwarding, active-version removal, default aliases, and exit codes.
Formatting, clippy with warnings denied, unit/integration tests, the dependency audit, and actionlint are required checks.
Windows-only exit-code and `.cmd` behavior are checked on the native Windows CI runner.
A Linux smoke test downloads, verifies, installs, and runs official Maven with a real JDK.

## Limits

This is a source review and targeted regression pass, not a formal proof or an external penetration test.
It does not include sustained fuzzing, every supported CPU architecture, a live tagged release, or a comprehensive secret-history audit.
A basic scan of repository text found no known token/private-key patterns.

Maven Central, operating-system certificate roots, user-configured proxies, Java, the shell environment, and locally installed binaries remain trusted inputs.
An attacker who can modify the user's executable or storage already controls the code MVNVM runs.
Checksums from the same source do not protect against a compromised publisher.
Release artifacts are not independently signed or attested.
