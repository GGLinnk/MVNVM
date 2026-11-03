use std::str::FromStr;

use super::{MavenVersion, VersionError, constants::LATEST_SELECTOR};

/// Select an exact installed distribution or resolve the newest stable release.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VersionRequest {
    Latest,
    Exact(MavenVersion),
}

impl FromStr for VersionRequest {
    type Err = VersionError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value == LATEST_SELECTOR {
            return Ok(Self::Latest);
        }

        value.parse().map(Self::Exact)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latest_is_distinct_from_an_exact_version() -> Result<(), VersionError> {
        assert_eq!("latest".parse::<VersionRequest>()?, VersionRequest::Latest);
        assert!(matches!(
            "3.9.9".parse::<VersionRequest>()?,
            VersionRequest::Exact(_)
        ));
        assert!("../latest".parse::<VersionRequest>().is_err());

        Ok(())
    }
}
