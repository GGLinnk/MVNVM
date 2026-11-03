pub(super) const MAX_ENTRY_COUNT: usize = 20_000;
pub(super) const MAX_EXTRACTED_BYTES: u64 = 512 * 1024 * 1024;
pub(super) const REQUIRED_LAUNCHERS: [&str; 2] = ["mvn", "mvn.cmd"];

#[cfg(unix)]
pub(super) const EXECUTABLE_LAUNCHERS: [&str; 3] = ["mvn", "mvnDebug", "mvnyjp"];
#[cfg(unix)]
pub(super) const FILE_MODE: u32 = 0o644;
#[cfg(unix)]
pub(super) const EXECUTABLE_MODE: u32 = 0o755;

pub(super) const FORBIDDEN_PATH_CHARACTERS: [char; 8] = ['\\', ':', '<', '>', '"', '|', '?', '*'];
pub(super) const RESERVED_WINDOWS_NAMES: [&str; 4] = ["CON", "PRN", "AUX", "NUL"];
pub(super) const FIRST_PRINTABLE_BYTE: u8 = 32;
pub(super) const DELETE_BYTE: u8 = 127;
pub(super) const NUMBERED_DEVICE_NAME_LENGTH: usize = 4;
pub(super) const NUMBERED_DEVICE_PREFIXES: [&str; 2] = ["COM", "LPT"];

#[cfg(test)]
pub(super) const TEST_VERSION: &str = "3.9.9";
#[cfg(test)]
pub(super) const TEST_PREFIX: &str = "apache-maven-3.9.9";
#[cfg(test)]
pub(super) const ZIP_CENTRAL_SIGNATURE: &[u8] = b"PK\x01\x02";
#[cfg(test)]
pub(super) const ZIP_CENTRAL_HEADER_LENGTH: usize = 46;
#[cfg(test)]
pub(super) const ZIP_HOST_SYSTEM_OFFSET: usize = 5;
#[cfg(test)]
pub(super) const ZIP_UNCOMPRESSED_SIZE_OFFSET: usize = 24;
#[cfg(test)]
pub(super) const ZIP_EXTERNAL_ATTRIBUTES_OFFSET: usize = 38;
#[cfg(test)]
pub(super) const ZIP_INTEGER_WIDTH: usize = 4;
#[cfg(test)]
pub(super) const ZIP_UNIX_HOST_SYSTEM: u8 = 3;
#[cfg(test)]
pub(super) const TEST_UNSAFE_FILE_MODE: u32 = 0o106777;
#[cfg(test)]
pub(super) const ZIP_UNIX_MODE_SHIFT: u32 = 16;
