use std::{fmt, str::FromStr};

use super::{constants::DEFAULT_TAG, error::ArgumentError};

/// A release tag matching the workspace package version.
#[derive(Clone, Debug)]
pub(crate) struct ReleaseTag;

impl FromStr for ReleaseTag {
    type Err = ArgumentError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value != DEFAULT_TAG {
            return Err(ArgumentError::VersionMismatch {
                expected: DEFAULT_TAG,
            });
        }

        Ok(Self)
    }
}

impl fmt::Display for ReleaseTag {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(DEFAULT_TAG)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tag_must_match_the_workspace_version() -> Result<(), ArgumentError> {
        let tag: ReleaseTag = DEFAULT_TAG.parse()?;

        assert_eq!(tag.to_string(), DEFAULT_TAG);
        assert!("v999.0.0".parse::<ReleaseTag>().is_err());

        Ok(())
    }
}
