# TLS and dependency review

MVNVM uses rustls with the pure Rust `rustls-rustcrypto-azul` provider for HTTPS downloads.
It supports TLS 1.2 and TLS 1.3, validates the server certificate and hostname, and retains reqwest's standard proxy handling.
The provider is configured on this client rather than installed as a process-wide default.

The provider currently resolves `rsa` 0.10.0-rc.19 because it requires the `rsa/sha2` feature.
`rsa` 0.10.0-rc.20 removed that feature, so using it requires a compatible provider release.
Recheck this constraint when updating the provider.

## Scoped RSA advisory exception

The provider depends on `rsa`, which is affected by [RUSTSEC-2023-0071](https://rustsec.org/advisories/RUSTSEC-2023-0071.html).
The advisory describes private-key recovery through timing leaks in private RSA operations.
The advisory lists no patched versions and links the [upstream tracking issue](https://github.com/RustCrypto/RSA/issues/626).

MVNVM uses RSA only to verify public signatures in server certificates and TLS handshakes.
It has no TLS server, RSA decryption, signing identity, or client certificate configuration.
Its `NoPrivateKeys` provider rejects every request to load a private key, and its rustls client explicitly disables client authentication.
Consequently, the private RSA operations described in this advisory are unreachable through MVNVM's download client.
Regression tests check that the configured provider rejects a valid private key and that client authentication stays disabled.

`.cargo/audit.toml` records a specific exception for this advisory.
This is a reachability-based exception, not a claim that the dependency is fixed or that the dependency tree has no advisories.
Remove the exception when an upstream fix becomes available, and reassess it before introducing any private-key operation, client authentication, or TLS server.
New advisories remain subject to the normal audit gate.

## Scoped unmaintained-macro exception

The provider also depends on `paste` 1.0.15, covered by [RUSTSEC-2024-0436](https://rustsec.org/advisories/RUSTSEC-2024-0436.html).
This advisory reports that the project is unmaintained; it does not allege a vulnerability.
The provider uses `paste!` during compilation to assemble identifiers in its cryptographic implementation templates.
The procedural macro is not a runtime library and does not process downloaded Maven archives, certificates, or network traffic.
Its generated provider code does run in MVNVM, so the macro remains part of the build supply chain.

The second audit exception accepts this transitive maintenance limitation while retaining the compatible pure Rust provider.
It is separate from the RSA reachability argument and does not claim that unmaintained software is risk-free.
Remove it when the provider migrates to a maintained alternative, and reassess it if a vulnerability is reported in `paste` or its usage changes.
The audit command still uses `--deny warnings`; only these two named advisories are excluded.

## Platform trust and compatibility

`rustls-native-certs` reads the platform trust store and honors its standard `SSL_CERT_FILE` and `SSL_CERT_DIR` settings.
This preserves enterprise certificate authorities and HTTPS proxies without bypassing certificate verification.
Malformed or obsolete entries are skipped when usable roots remain; an empty usable store is an error.
Reading the Windows or macOS trust store requires operating-system APIs, an unavoidable platform interface rather than a C cryptographic implementation.

The alternative `rustls-pure` provider rejects RSA-signed certificate chains and only supports TLS 1.3.
That would break compatible server and enterprise trust chains, so MVNVM keeps RSA public-signature verification while blocking private-key operations.
