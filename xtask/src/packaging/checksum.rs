use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
};

use sha2::{Digest, Sha256};

use super::{constants::HASH_BUFFER_SIZE, error::PackagingError};

pub(super) fn write_checksum(archive: &Path) -> Result<(), PackagingError> {
    let mut input = File::open(archive)?;
    let mut hash = Sha256::new();
    let mut buffer = [0_u8; HASH_BUFFER_SIZE];

    loop {
        let count = input.read(&mut buffer)?;

        if count == 0 {
            break;
        }

        hash.update(&buffer[..count]);
    }

    let filename = archive
        .file_name()
        .ok_or(PackagingError::MissingFilename)?
        .to_string_lossy();
    let parent = archive.parent().ok_or(PackagingError::MissingParent)?;
    let checksum_path = archive.with_file_name(format!("{filename}.sha256"));
    let digest = base16ct::lower::encode_string(&hash.finalize());
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;

    writeln!(temporary, "{digest}  {filename}")?;
    temporary.as_file().sync_all()?;
    temporary
        .persist(checksum_path)
        .map_err(|error| error.error)?;

    Ok(())
}
