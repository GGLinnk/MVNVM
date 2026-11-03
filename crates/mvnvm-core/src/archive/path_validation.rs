use std::path::{Component, Path};

use super::{
    ArchiveError,
    constants::{
        DELETE_BYTE, FIRST_PRINTABLE_BYTE, FORBIDDEN_PATH_CHARACTERS, NUMBERED_DEVICE_NAME_LENGTH,
        NUMBERED_DEVICE_PREFIXES, RESERVED_WINDOWS_NAMES,
    },
};

pub(super) fn validate_name(name: &str) -> Result<(), ArchiveError> {
    let has_control_byte = name
        .bytes()
        .any(|byte| byte < FIRST_PRINTABLE_BYTE || byte == DELETE_BYTE);

    if !name.is_ascii() || has_control_byte || name.contains(FORBIDDEN_PATH_CHARACTERS) {
        return Err(ArchiveError::UnsafePath(name.to_owned()));
    }

    for component in name.trim_end_matches('/').split('/') {
        validate_component(component)?;
    }

    Ok(())
}

pub(super) fn validate_root(path: &Path, prefix: &str) -> Result<(), ArchiveError> {
    match path.components().next() {
        Some(Component::Normal(component)) if component == prefix => Ok(()),
        _ => Err(ArchiveError::UnexpectedRoot),
    }
}

fn validate_component(component: &str) -> Result<(), ArchiveError> {
    let invalid_component =
        component.is_empty() || matches!(component, "." | "..") || component.ends_with(['.', ' ']);

    if invalid_component || is_reserved_device(component) {
        return Err(ArchiveError::UnsafePath(component.to_owned()));
    }

    Ok(())
}

fn is_reserved_device(component: &str) -> bool {
    let basename = component
        .split_once('.')
        .map_or(component, |(basename, _)| basename)
        .to_ascii_uppercase();

    if RESERVED_WINDOWS_NAMES.contains(&basename.as_str()) {
        return true;
    }

    let numbered_device_prefix = NUMBERED_DEVICE_PREFIXES
        .iter()
        .any(|prefix| basename.starts_with(prefix));
    let numbered_device_suffix = matches!(basename.as_bytes().last(), Some(b'1'..=b'9'));

    basename.len() == NUMBERED_DEVICE_NAME_LENGTH
        && numbered_device_prefix
        && numbered_device_suffix
}
