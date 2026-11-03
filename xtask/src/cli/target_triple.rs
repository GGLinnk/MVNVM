use std::{fmt, str::FromStr};

use super::{
    constants::{MAX_TARGET_LENGTH, MIN_TARGET_COMPONENTS},
    error::ArgumentError,
};

/// A target name safe to use in a release artifact filename.
#[derive(Clone, Debug)]
pub(crate) struct TargetTriple(String);

impl TargetTriple {
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for TargetTriple {
    type Err = ArgumentError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let components: Vec<_> = value.split('-').collect();
        let valid_components = components.iter().all(|component| {
            !component.is_empty()
                && component
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        });

        if value.len() > MAX_TARGET_LENGTH
            || components.len() < MIN_TARGET_COMPONENTS
            || !valid_components
        {
            return Err(ArgumentError::InvalidTarget);
        }

        Ok(Self(value.to_owned()))
    }
}

impl fmt::Display for TargetTriple {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_names_cannot_escape_the_output_directory() -> Result<(), ArgumentError> {
        let target: TargetTriple = "x86_64-unknown-linux-gnu".parse()?;

        assert_eq!(target.as_str(), "x86_64-unknown-linux-gnu");

        for value in ["../outside", "/tmp/archive", "x86_64--linux-gnu", "target"] {
            assert!(value.parse::<TargetTriple>().is_err());
        }

        Ok(())
    }
}
