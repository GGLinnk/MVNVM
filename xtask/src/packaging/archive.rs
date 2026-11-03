use std::{fs::File, path::Path};

use zip::{ZipWriter, write::SimpleFileOptions};

use super::{
    constants::{DOCUMENT_MODE, DOCUMENTS, EXECUTABLE_MODE},
    error::PackagingError,
};

pub(super) fn write_archive(
    workspace: &Path,
    executable: &Path,
    archive: &Path,
) -> Result<(), PackagingError> {
    let directory = archive.parent().ok_or(PackagingError::MissingParent)?;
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
