use std::io::Read;

use super::DistributionError;

/// Read a text response while detecting truncation at the configured limit.
pub(super) fn read_text(response: impl Read, limit: u64) -> Result<String, DistributionError> {
    let mut text = String::new();
    response
        .take(limit.saturating_add(1))
        .read_to_string(&mut text)?;

    if text.len() as u64 > limit {
        return Err(DistributionError::ResponseTooLarge { limit });
    }

    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::{DistributionError, read_text};

    #[test]
    fn complete_responses_at_the_limit_are_accepted() -> Result<(), DistributionError> {
        assert_eq!(read_text(&b"abc"[..], 3)?, "abc");

        Ok(())
    }

    #[test]
    fn oversized_responses_are_not_silently_truncated() {
        assert!(matches!(
            read_text(&b"abcd"[..], 3),
            Err(DistributionError::ResponseTooLarge { limit: 3 })
        ));
    }
}
