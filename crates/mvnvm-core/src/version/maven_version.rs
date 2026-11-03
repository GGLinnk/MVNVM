use std::{cmp::Ordering, fmt, str::FromStr};

use super::{
    VersionError,
    constants::{CORE_COMPONENT_COUNT, MAX_VERSION_LENGTH},
    version_part::VersionPart,
};

/// A validated Maven distribution version that is safe to use as a path component.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct MavenVersion(String);

impl MavenVersion {
    /// Return the exact distribution identifier.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Return whether this version has no prerelease qualifier.
    pub fn is_stable(&self) -> bool {
        !self.0.contains('-')
    }

    fn core(&self) -> impl Iterator<Item = u64> + '_ {
        let core = self
            .0
            .split_once('-')
            .map_or(self.as_str(), |(core, _)| core);

        core.split('.').map(|part| {
            part.parse()
                .expect("MavenVersion construction validates every core component as u64")
        })
    }

    fn qualifier(&self) -> impl Iterator<Item = VersionPart> + '_ {
        let suffix = self.0.split_once('-').map_or("", |(_, suffix)| suffix);

        suffix.split(['-', '.']).map(VersionPart::from)
    }
}

impl FromStr for MavenVersion {
    type Err = VersionError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        validate_length(value)?;
        validate_core(value)?;
        validate_characters(value)?;
        validate_qualifier(value)?;

        Ok(Self(value.to_owned()))
    }
}

impl fmt::Display for MavenVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl Ord for MavenVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        self.core()
            .cmp(other.core())
            .then_with(|| self.is_stable().cmp(&other.is_stable()))
            .then_with(|| self.qualifier().cmp(other.qualifier()))
            // Preserve the Eq/Ord contract for differently cased qualifiers.
            .then_with(|| self.0.cmp(&other.0))
    }
}

impl PartialOrd for MavenVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn validate_length(value: &str) -> Result<(), VersionError> {
    if value.is_empty() || value.len() > MAX_VERSION_LENGTH {
        return Err(VersionError::InvalidLength);
    }

    Ok(())
}

fn validate_core(value: &str) -> Result<(), VersionError> {
    let core = value.split_once('-').map_or(value, |(core, _)| core);
    let mut parts = core.split('.');

    if parts.clone().count() != CORE_COMPONENT_COUNT || !parts.all(is_core_component) {
        return Err(VersionError::InvalidCore);
    }

    Ok(())
}

fn is_core_component(part: &str) -> bool {
    !part.is_empty()
        && (part.len() == 1 || !part.starts_with('0'))
        && part.bytes().all(|byte| byte.is_ascii_digit())
        && part.parse::<u64>().is_ok()
}

fn validate_characters(value: &str) -> Result<(), VersionError> {
    if !value
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
    {
        return Err(VersionError::InvalidCharacters);
    }

    Ok(())
}

fn validate_qualifier(value: &str) -> Result<(), VersionError> {
    let Some((_, qualifier)) = value.split_once('-') else {
        return Ok(());
    };

    if qualifier
        .split(['-', '.'])
        .any(|part| part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_alphanumeric()))
    {
        return Err(VersionError::InvalidQualifier);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unsafe_or_noncanonical_versions() {
        for invalid in [
            "../3.9.9",
            "3.9.9/../../bad",
            "3.9",
            "",
            "3.9.9;id",
            "3.9.9\\bad",
            "latest",
            "3.09.9",
            "3.9.9-",
            "4.0.0-rc-4.",
            "4.0.0-rc--4",
        ] {
            assert!(invalid.parse::<MavenVersion>().is_err(), "{invalid}");
        }
    }

    #[test]
    fn accepts_stable_and_prerelease_identifiers() -> Result<(), VersionError> {
        for input in ["3.9.9", "4.0.0-rc-4", "3.10.0"] {
            let version: MavenVersion = input.parse()?;

            assert_eq!(version.as_str(), input);
            assert_eq!(version.to_string(), input);
            assert_eq!(version.is_stable(), !input.contains('-'));
        }

        Ok(())
    }

    #[test]
    fn sorts_release_numbers_and_qualifiers_numerically() -> Result<(), VersionError> {
        for (newer, older) in [
            ("3.10.0", "3.9.9"),
            ("4.0.0", "4.0.0-rc-4"),
            ("4.0.0-alpha-12", "4.0.0-alpha-2"),
        ] {
            assert!(newer.parse::<MavenVersion>()? > older.parse::<MavenVersion>()?);
        }

        Ok(())
    }

    #[test]
    fn ordering_and_equality_agree_for_case_variants() -> Result<(), VersionError> {
        let lower: MavenVersion = "4.0.0-rc-4".parse()?;
        let upper: MavenVersion = "4.0.0-RC-4".parse()?;

        assert_ne!(lower, upper);
        assert_ne!(lower.cmp(&upper), Ordering::Equal);

        Ok(())
    }
}
