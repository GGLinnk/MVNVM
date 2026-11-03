use std::path::PathBuf;

use serde::Deserialize;

use super::artifact_target::ArtifactTarget;

/// Decode executable artifacts while ignoring Cargo's unrelated build messages.
#[derive(Deserialize)]
#[serde(tag = "reason", rename_all = "kebab-case")]
pub(super) enum CargoMessage {
    CompilerArtifact {
        target: ArtifactTarget,
        executable: Option<PathBuf>,
    },

    #[serde(other)]
    Other,
}
