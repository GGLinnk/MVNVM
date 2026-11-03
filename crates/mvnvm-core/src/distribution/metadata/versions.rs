use serde::Deserialize;

use crate::MavenVersion;

#[derive(Deserialize)]
pub(super) struct Versions {
    #[serde(rename = "version", default)]
    items: Vec<String>,
}

impl Versions {
    pub(super) fn into_versions(self) -> Vec<MavenVersion> {
        self.items
            .into_iter()
            .filter_map(|version| version.parse().ok())
            .collect()
    }
}
