use serde::Deserialize;

use crate::MavenVersion;

use super::versions::Versions;

#[derive(Deserialize)]
pub(super) struct Versioning {
    versions: Versions,
}

impl Versioning {
    pub(super) fn into_versions(self) -> Vec<MavenVersion> {
        self.versions.into_versions()
    }
}
