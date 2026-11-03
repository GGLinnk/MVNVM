/// One component of a prerelease identifier's natural ordering.
#[derive(Eq, PartialEq, Ord, PartialOrd)]
pub(super) enum VersionPart {
    Number(u64),
    Text(String),
}

impl From<&str> for VersionPart {
    fn from(part: &str) -> Self {
        match part.parse() {
            Ok(number) => Self::Number(number),
            Err(_) => Self::Text(part.to_ascii_lowercase()),
        }
    }
}
