use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
};

use sha2::{Digest, Sha256};
use zip::{ZipWriter, write::SimpleFileOptions};

use super::{
    constants::{DOCUMENT_MODE, DOCUMENTS, EXECUTABLE_MODE, HASH_BUFFER_SIZE},
    error::PackagingError,
};

pub(super) fn write_archive(
    workspace: &Path,
    executable: &Path,
    archive: &Path,
) -> Result<(), PackagingError> {
    let directory = archive.parent().ok_or(PackagingError::MissingWorkspace)?;
    let mut temporary = tempfile::NamedTempFile::new_in(directory)?;
    let mut writer = ZipWriter::new(temporary.as_file_mut());
    let executable_name = executable
        .file_name()
        .ok_or(PackagingError::MissingFilename)?;

    add_file(
        &mut writer,
        executable,
        &executable_name.to_string_lossy(),
        EXECUTABLE_MODE,
    )?;

    for document in DOCUMENTS {
        add_file(
            &mut writer,
            &workspace.join(document),
            document,
            DOCUMENT_MODE,
        )?;
    }

    writer.finish()?;
    temporary.as_file().sync_all()?;
    temporary.persist(archive).map_err(|error| error.error)?;

    Ok(())
}

fn add_file(
    writer: &mut ZipWriter<&mut File>,
    source: &Path,
    name: &str,
    mode: u32,
) -> Result<(), PackagingError> {
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(mode);
    let mut input = File::open(source)?;

    writer.start_file(name, options)?;
    std::io::copy(&mut input, writer)?;

    Ok(())
}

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
    let checksum_path = archive.with_file_name(format!("{filename}.sha256"));
    let mut checksum = File::create(checksum_path)?;

    writeln!(checksum, "{:x}  {filename}", hash.finalize())?;

    Ok(())
}
