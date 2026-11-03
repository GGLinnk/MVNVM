use serde::Deserialize;

use crate::MavenVersion;

use super::versioning::Versioning;

#[derive(Deserialize)]
pub(in crate::distribution) struct RepositoryMetadata {
    versioning: Versioning,
}

impl RepositoryMetadata {
    pub(in crate::distribution) fn into_versions(self) -> Vec<MavenVersion> {
        self.versioning.into_versions()
    }
}
