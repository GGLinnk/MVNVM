use std::sync::Arc;

use rustls::{Error, crypto::KeyProvider, pki_types::PrivateKeyDer, sign::SigningKey};

/// Reject private-key operations in the download client's crypto provider.
#[derive(Debug)]
pub(super) struct NoPrivateKeys;

impl KeyProvider for NoPrivateKeys {
    fn load_private_key(
        &self,
        _key_der: PrivateKeyDer<'static>,
    ) -> Result<Arc<dyn SigningKey>, Error> {
        Err(Error::General(
            "Maven downloads do not support TLS private keys".to_owned(),
        ))
    }
}
