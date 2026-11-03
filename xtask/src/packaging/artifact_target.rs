use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct ArtifactTarget {
    pub(super) name: String,
}
