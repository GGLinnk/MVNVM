use rustls::{ClientConfig, RootCertStore};

use super::{DistributionError, no_private_keys::NoPrivateKeys};

/// Select a pure-Rust provider without changing process-global TLS defaults.
pub(super) fn configuration() -> Result<ClientConfig, DistributionError> {
    configuration_with_roots(system_roots()?)
}

fn configuration_with_roots(roots: RootCertStore) -> Result<ClientConfig, DistributionError> {
    let mut provider = rustls_rustcrypto::provider();

    // Downloads verify server signatures but never need private keys. Keep the
    // private RSA operations covered by RUSTSEC-2023-0071 unreachable here.
    provider.key_provider = &NoPrivateKeys;

    Ok(ClientConfig::builder_with_provider(provider.into())
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth())
}

fn system_roots() -> Result<RootCertStore, DistributionError> {
    // This reader owns standard SSL_CERT_FILE/SSL_CERT_DIR handling and the
    // operating system's certificate APIs; MVNVM does not redefine those inputs.
    let certificates = rustls_native_certs::load_native_certs();

    let mut roots = RootCertStore::empty();

    // Native stores can contain obsolete or malformed entries alongside valid
    // roots; use the valid certificates just as reqwest's native-root loader does.
    roots.add_parsable_certificates(certificates.certs);

    if roots.is_empty() {
        if !certificates.errors.is_empty() {
            return Err(DistributionError::CertificateStore(certificates.errors));
        }

        return Err(DistributionError::NoRootCertificates);
    }

    Ok(roots)
}

#[cfg(test)]
mod tests {
    use rustls::{RootCertStore, pki_types::PrivateKeyDer};

    use super::{DistributionError, configuration_with_roots};

    #[test]
    fn download_tls_disables_client_authentication() -> Result<(), DistributionError> {
        let configuration = configuration_with_roots(RootCertStore::empty())?;

        assert!(!configuration.client_auth_cert_resolver.has_certs());

        Ok(())
    }

    #[test]
    fn download_provider_rejects_an_otherwise_valid_private_key() -> Result<(), DistributionError> {
        let configuration = configuration_with_roots(RootCertStore::empty())?;
        let unguarded_provider = rustls_rustcrypto::provider();

        assert!(
            unguarded_provider
                .key_provider
                .load_private_key(synthetic_key())
                .is_ok()
        );
        assert!(
            configuration
                .crypto_provider()
                .key_provider
                .load_private_key(synthetic_key())
                .is_err()
        );

        Ok(())
    }

    fn synthetic_key() -> PrivateKeyDer<'static> {
        // PKCS#8 Ed25519 with an all-zero test seed; this is never an identity.
        let mut der = vec![
            0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22,
            0x04, 0x20,
        ];
        der.extend_from_slice(&[0; 32]);

        PrivateKeyDer::Pkcs8(der.into())
    }
}
