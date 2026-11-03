use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use fs2::FileExt;
use serde::Deserialize;
use sha2::{Digest, Sha512};
use std::{
    env,
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Component, Path, PathBuf},
    process::Command,
    time::Duration,
};

const REPOSITORY: &str = "https://repo.maven.apache.org/maven2/org/apache/maven/apache-maven";
const MAX_ARCHIVE: u64 = 128 * 1024 * 1024;
const MAX_EXTRACTED: u64 = 512 * 1024 * 1024;

#[derive(Parser)]
#[command(
    version,
    args_override_self = true,
    about = "Maven Version Manager — user-space installs, no administrator required"
)]
struct Cli {
    /// Override ~/.local/maven (also MVNVM_HOME).
    #[arg(long, global = true)]
    home: Option<PathBuf>,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List installed versions, or official releases with --remote.
    List {
        #[arg(long)]
        remote: bool,
    },
    /// Download an official Maven binary ZIP and verify its SHA-512.
    Download { version: String },
    /// Download, verify and install Maven (use `latest` for latest stable).
    Install { version: String },
    /// Select the default version, or the current project's .maven-version.
    Use { version: Option<String> },
    /// Pin an installed version to .maven-version in the current directory.
    Pin { version: String },
    /// Show the effective version (project pin takes priority).
    Current,
    /// Remove an installed version; cannot remove the selected default.
    Uninstall { version: String },
    /// Execute Maven using the effective version without configuring PATH.
    Exec {
        #[arg(long, hide = true)]
        debug_launcher: bool,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<OsString>,
    },
    /// Create mvn/mvnDebug shims; prints the directory to add to PATH.
    Init,
    /// Install the mm shortcut alongside the Maven launchers.
    Alias,
    /// Print storage and PATH information.
    Doctor,
}

struct Manager {
    root: PathBuf,
}

#[derive(Deserialize)]
struct Metadata {
    versioning: Versioning,
}
#[derive(Deserialize)]
struct Versioning {
    versions: Versions,
}
#[derive(Deserialize)]
struct Versions {
    #[serde(rename = "version", default)]
    items: Vec<String>,
}

fn valid_version(version: &str) -> Result<()> {
    ensure!(
        version.len() <= 64 && !version.is_empty(),
        "Invalid Maven version"
    );
    let core = version.split_once('-').map_or(version, |(core, _)| core);
    let parts: Vec<_> = core.split('.').collect();
    ensure!(
        parts.len() == 3
            && parts.iter().all(|p| !p.is_empty()
                && (p.len() == 1 || !p.starts_with('0'))
                && p.bytes().all(|b| b.is_ascii_digit())
                && p.parse::<u64>().is_ok()),
        "Expected a Maven version such as 3.9.9"
    );
    ensure!(
        version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-'),
        "Invalid Maven version"
    );
    if let Some((_, suffix)) = version.split_once('-') {
        ensure!(
            suffix
                .split(['-', '.'])
                .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric())),
            "Invalid Maven version qualifier"
        );
    }
    Ok(())
}

// A repository-controlled pin must never become an unbounded read or a FIFO open.
fn read_version_file(path: &Path) -> Result<Option<String>> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    ensure!(
        metadata.file_type().is_file(),
        "Version file must be a regular file: {}",
        path.display()
    );
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let file = options.open(path)?;
    ensure!(
        file.metadata()?.is_file(),
        "Version file must be a regular file"
    );
    let mut contents = String::new();
    file.take(129).read_to_string(&mut contents)?;
    ensure!(
        contents.len() <= 128,
        "Version file exceeds 128 bytes: {}",
        path.display()
    );
    let v = contents.trim();
    valid_version(v).with_context(|| format!("Invalid pin or default: {}", path.display()))?;
    Ok(Some(v.to_owned()))
}

#[derive(Eq, PartialEq, Ord, PartialOrd)]
enum VersionPart {
    Number(u64),
    Text(String),
}

fn version_key(v: &str) -> (Vec<u64>, bool, Vec<VersionPart>) {
    let (core, suffix) = v.split_once('-').unwrap_or((v, ""));
    (
        core.split('.').map(|s| s.parse().unwrap_or(0)).collect(),
        suffix.is_empty(),
        suffix
            .split(['-', '.'])
            .map(|part| match part.parse::<u64>() {
                Ok(n) => VersionPart::Number(n),
                Err(_) => VersionPart::Text(part.to_ascii_lowercase()),
            })
            .collect(),
    )
}

fn client() -> Result<reqwest::blocking::Client> {
    Ok(reqwest::blocking::Client::builder()
        .https_only(true)
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(300))
        .user_agent(concat!("mvnvm/", env!("CARGO_PKG_VERSION")))
        .build()?)
}

fn releases() -> Result<Vec<String>> {
    let mut xml = String::new();
    client()?
        .get(format!("{REPOSITORY}/maven-metadata.xml"))
        .send()?
        .error_for_status()?
        .take(2 * 1024 * 1024)
        .read_to_string(&mut xml)?;
    let metadata: Metadata =
        quick_xml::de::from_str(&xml).context("Invalid Maven repository metadata")?;
    let mut versions: Vec<_> = metadata
        .versioning
        .versions
        .items
        .into_iter()
        .filter(|v| valid_version(v).is_ok())
        .collect();
    versions.sort_by_cached_key(|v| version_key(v));
    Ok(versions)
}

fn resolve(version: &str) -> Result<String> {
    if version == "latest" {
        releases()?
            .into_iter()
            .rev()
            .find(|v| !v.contains('-'))
            .context("No stable Maven release found")
    } else {
        valid_version(version)?;
        Ok(version.to_owned())
    }
}

fn checksum_matches(path: &Path, expected: &str) -> Result<bool> {
    let hash = expected
        .split_whitespace()
        .next()
        .context("Empty SHA-512 checksum")?;
    ensure!(
        hash.len() == 128 && hash.bytes().all(|b| b.is_ascii_hexdigit()),
        "Malformed SHA-512 checksum"
    );
    let mut file = File::open(path)?;
    let mut digest = Sha512::new();
    let mut buffer = [0u8; 65536];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        digest.update(&buffer[..n]);
    }
    Ok(format!("{:x}", digest.finalize()).eq_ignore_ascii_case(hash))
}

/// Validate portable paths, then enforce limits on actual decompressed bytes.
fn extract(archive: &Path, destination: &Path, version: &str) -> Result<()> {
    let mut zip = zip::ZipArchive::new(File::open(archive)?)?;
    let prefix = format!("apache-maven-{version}");
    ensure!(zip.len() <= 20000, "Archive contains too many entries");
    let mut declared = 0u64;
    let mut names = std::collections::HashSet::new();
    for i in 0..zip.len() {
        let entry = zip.by_index(i)?;
        let entry_name = entry.name()?;
        let name = entry_name.trim_end_matches('/');
        ensure!(
            entry_name.is_ascii() && !entry_name.bytes().any(|b| b < 32 || b == 127),
            "Nonportable ZIP path"
        );
        ensure!(
            !entry_name.contains(['\\', ':', '<', '>', '"', '|', '?', '*']),
            "Unsafe ZIP path"
        );
        for part in name.split('/') {
            ensure!(
                !part.is_empty() && part != "." && part != ".." && !part.ends_with(['.', ' ']),
                "Unsafe ZIP path component"
            );
            let base = part.split('.').next().unwrap_or("").to_ascii_uppercase();
            ensure!(
                !matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
                    && !(base.len() == 4
                        && (base.starts_with("COM") || base.starts_with("LPT"))
                        && matches!(base.as_bytes()[3], b'1'..=b'9')),
                "Reserved Windows ZIP path"
            );
        }
        let path = entry.enclosed_name().context("Unsafe ZIP path")?;
        ensure!(
            matches!(path.components().next(), Some(Component::Normal(p)) if p == prefix.as_str()),
            "Unexpected archive root"
        );
        ensure!(!entry.is_symlink(), "ZIP symlinks are not supported");
        ensure!(
            names.insert(name.to_ascii_lowercase()),
            "Duplicate ZIP path"
        );
        declared = declared
            .checked_add(entry.size())
            .context("Archive size overflow")?;
        ensure!(
            declared <= MAX_EXTRACTED,
            "Extracted archive exceeds size limit"
        );
    }
    let mut total = 0u64;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let path = destination.join(entry.enclosed_name().context("Unsafe ZIP path")?);
        if entry.is_dir() {
            fs::create_dir_all(path)?;
            continue;
        }
        fs::create_dir_all(path.parent().context("Missing ZIP parent")?)?;
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        let expected = entry.size();
        // Count bytes, independent of untrusted central-directory sizes.
        let copied = std::io::copy(
            &mut (&mut entry).take((MAX_EXTRACTED - total).min(expected) + 1),
            &mut output,
        )?;
        total += copied;
        ensure!(
            total <= MAX_EXTRACTED && copied == expected,
            "ZIP entry exceeds declared size or extraction limit"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o644))?;
        }
    }
    let bin = destination.join(prefix).join("bin");
    ensure!(
        bin.join("mvn").is_file() && bin.join("mvn.cmd").is_file(),
        "Archive is missing Maven launchers"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for name in ["mvn", "mvnDebug", "mvnyjp"] {
            let path = bin.join(name);
            if path.is_file() {
                fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
            }
        }
    }
    Ok(())
}

impl Manager {
    fn new(home: Option<PathBuf>) -> Result<Self> {
        let root = home
            .or_else(|| env::var_os("MVNVM_HOME").map(PathBuf::from))
            .or_else(|| dirs::home_dir().map(|p| p.join(".local/maven")))
            .context("Cannot find home directory; set MVNVM_HOME")?;
        ensure!(
            root.is_absolute(),
            "MVNVM_HOME / --home must be an absolute path"
        );
        Ok(Self { root })
    }
    fn lock(&self) -> Result<File> {
        fs::create_dir_all(&self.root)?;
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(self.root.join(".lock"))?;
        file.try_lock_exclusive()
            .context("Another MVNVM operation is running")?;
        Ok(file)
    }
    fn install_path(&self, version: &str) -> PathBuf {
        self.root.join("versions").join(version)
    }
    fn installed(&self, version: &str) -> bool {
        self.install_path(version)
            .join("bin")
            .join(if cfg!(windows) { "mvn.cmd" } else { "mvn" })
            .is_file()
    }
    fn default_version(&self) -> Result<Option<String>> {
        read_version_file(&self.root.join("default"))
    }
    fn effective(&self) -> Result<String> {
        let cwd = env::current_dir()?;
        for dir in cwd.ancestors() {
            let pin = dir.join(".maven-version");
            if let Some(v) = read_version_file(&pin)? {
                ensure!(
                    self.installed(&v),
                    "Maven {v} pinned by {} is not installed; run `mvnvm install {v}`",
                    pin.display()
                );
                return Ok(v);
            }
        }
        let v = self
            .default_version()?
            .context("No version selected. Run `mvnvm use <version>`")?;
        ensure!(self.installed(&v), "Selected Maven {v} is not installed");
        Ok(v)
    }
    fn version_lease(&self, version: &str, exclusive: bool) -> Result<File> {
        let locks = self.root.join("locks");
        fs::create_dir_all(&locks)?;
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(locks.join(format!("{version}.lock")))?;
        if exclusive {
            FileExt::try_lock_exclusive(&file)
        } else {
            FileExt::try_lock_shared(&file)
        }
        .context("This Maven version is currently in use")?;
        Ok(file)
    }
    fn save(&self, path: &Path, content: &[u8]) -> Result<()> {
        let mut temp =
            tempfile::NamedTempFile::new_in(path.parent().context("Missing parent directory")?)?;
        temp.write_all(content)?;
        temp.as_file().sync_all()?;
        temp.persist(path).map_err(|e| e.error)?;
        Ok(())
    }
    fn download(&self, v: &str) -> Result<PathBuf> {
        let downloads = self.root.join("downloads");
        fs::create_dir_all(&downloads)?;
        let name = format!("apache-maven-{v}-bin.zip");
        let url = format!("{REPOSITORY}/{v}/{name}");
        let client = client()?;
        let mut checksum = String::new();
        client
            .get(format!("{url}.sha512"))
            .send()?
            .error_for_status()?
            .take(4096)
            .read_to_string(&mut checksum)
            .context("Cannot fetch official SHA-512 checksum")?;
        let cached = downloads.join(&name);
        if cached.is_file() && checksum_matches(&cached, &checksum)? {
            return Ok(cached);
        }
        eprintln!("Downloading Maven {v}…");
        let response = client.get(url).send()?.error_for_status()?;
        ensure!(
            response.content_length().is_none_or(|n| n <= MAX_ARCHIVE),
            "Archive exceeds download size limit"
        );
        let mut temp = tempfile::NamedTempFile::new_in(&downloads)?;
        let n = std::io::copy(&mut response.take(MAX_ARCHIVE + 1), &mut temp)?;
        ensure!(n <= MAX_ARCHIVE, "Archive exceeds download size limit");
        temp.flush()?;
        ensure!(
            checksum_matches(temp.path(), &checksum)?,
            "SHA-512 verification failed; archive was not installed"
        );
        temp.persist(&cached).map_err(|e| e.error)?;
        Ok(cached)
    }
    fn install(&self, v: &str) -> Result<()> {
        if self.installed(v) {
            println!("Maven {v} is already installed");
            return Ok(());
        }
        let target = self.install_path(v);
        ensure!(
            !target.exists(),
            "Incomplete installation at {}; remove it before retrying",
            target.display()
        );
        let archive = self.download(v)?;
        let versions = self.root.join("versions");
        fs::create_dir_all(&versions)?;
        let staging = tempfile::tempdir_in(&versions)?;
        extract(&archive, staging.path(), v)?;
        fs::rename(staging.path().join(format!("apache-maven-{v}")), target)?;
        println!("Installed Maven {v}. Select it with `mvnvm use {v}`");
        Ok(())
    }
    fn select(&self, v: &str) -> Result<()> {
        valid_version(v)?;
        ensure!(
            self.installed(v),
            "Maven {v} is not installed. Run `mvnvm install {v}`"
        );
        self.save(&self.root.join("default"), format!("{v}\n").as_bytes())?;
        println!("Default Maven: {v}");
        Ok(())
    }
    fn init(&self) -> Result<()> {
        let bin = self.root.join("bin");
        fs::create_dir_all(&bin)?;
        let exe = env::current_exe()?;
        // Shims use the invoking MVNVM executable and the same explicit storage root.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            for (name, debug) in [("mvn", false), ("mvnDebug", true)] {
                let body = format!(
                    "#!/bin/sh\nexec {} --home {} exec {}-- \"$@\"\n",
                    shell_quote(exe.as_os_str())?,
                    shell_quote(self.root.as_os_str())?,
                    if debug { "--debug-launcher " } else { "" }
                );
                let path = bin.join(name);
                self.save(&path, body.as_bytes())?;
                fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
            }
        }
        #[cfg(windows)]
        {
            let exe = batch_path(&exe)?;
            let root = batch_path(&self.root)?;
            for (name, debug) in [("mvn.cmd", false), ("mvnDebug.cmd", true)] {
                self.save(
                    &bin.join(name),
                    format!(
                        "@echo off\r\n\"{exe}\" --home \"{root}\" exec {}-- %*\r\n",
                        if debug { "--debug-launcher " } else { "" }
                    )
                    .as_bytes(),
                )?;
            }
        }
        println!("Add this directory to your user PATH:\n{}", bin.display());
        println!(
            "Keep the mvnvm executable at {} (rerun init if moved).",
            exe.display()
        );
        #[cfg(unix)]
        println!(
            "Install the mm shortcut: mvnvm --home {} alias",
            shell_quote(self.root.as_os_str())?
        );
        #[cfg(windows)]
        println!(
            "Install the mm shortcut (PowerShell): mvnvm --home '{}' alias",
            batch_path(&self.root)?.replace('\'', "''")
        );
        Ok(())
    }
    fn alias(&self) -> Result<()> {
        let bin = self.root.join("bin");
        fs::create_dir_all(&bin)?;
        let exe = env::current_exe()?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let path = bin.join("mm");
            self.save(
                &path,
                format!(
                    "#!/bin/sh\nexec {} --home {} \"$@\"\n",
                    shell_quote(exe.as_os_str())?,
                    shell_quote(self.root.as_os_str())?
                )
                .as_bytes(),
            )?;
            fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
        }
        #[cfg(windows)]
        {
            self.save(
                &bin.join("mm.cmd"),
                format!(
                    "@echo off\r\n\"{}\" --home \"{}\" %*\r\n",
                    batch_path(&exe)?,
                    batch_path(&self.root)?
                )
                .as_bytes(),
            )?;
        }
        println!(
            "Installed mm in {}. Add this directory to your user PATH.",
            bin.display()
        );
        Ok(())
    }
    fn run(&self, args: Vec<OsString>, debug: bool) -> Result<i32> {
        fs::create_dir_all(&self.root)?;
        let lease = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(self.root.join(".lock"))?;
        FileExt::try_lock_shared(&lease).context("Another MVNVM operation is running")?;
        let v = self.effective()?;
        let _version_lease = self.version_lease(&v, false)?;
        drop(lease);
        let home = self.install_path(&v);
        let launcher = home.join("bin").join(match (cfg!(windows), debug) {
            (true, false) => "mvn.cmd",
            (true, true) => "mvnDebug.cmd",
            (false, false) => "mvn",
            (false, true) => "mvnDebug",
        });
        let mut command = Command::new(launcher);
        command
            .args(args)
            .env("MAVEN_HOME", &home)
            .env("M2_HOME", &home);
        let status = command
            .status()
            .context("Cannot launch Maven; check that a compatible JDK is installed")?;
        #[cfg(unix)]
        {
            use std::os::unix::process::ExitStatusExt;
            Ok(status
                .code()
                .unwrap_or_else(|| 128 + status.signal().unwrap_or(1)))
        }
        #[cfg(not(unix))]
        Ok(status.code().unwrap_or(1))
    }
}

#[cfg(unix)]
fn shell_quote(value: &std::ffi::OsStr) -> Result<String> {
    let value = value.to_str().context("Shell shim paths must be UTF-8")?;
    Ok(format!("'{}'", value.replace('\'', "'\\''")))
}
#[cfg(windows)]
fn batch_path(path: &Path) -> Result<String> {
    let value = path.to_str().context("Shim paths must be UTF-8")?;
    ensure!(
        !value.contains(['%', '!', '\r', '\n', '"']),
        "Batch shim paths cannot contain %, !, quotes or line breaks"
    );
    Ok(value.into())
}

fn execute(cli: Cli) -> Result<i32> {
    let manager = Manager::new(cli.home)?;
    match cli.command {
        Commands::List { remote: true } => {
            for v in releases()? {
                println!("{v}");
            }
        }
        Commands::List { remote: false } => {
            let path = manager.root.join("versions");
            if !path.exists() {
                println!("No Maven versions installed");
                return Ok(0);
            }
            let mut versions = Vec::new();
            for entry in fs::read_dir(path)? {
                let entry = entry?;
                let v = entry.file_name().to_string_lossy().into_owned();
                if valid_version(&v).is_ok() && manager.installed(&v) {
                    versions.push(v);
                }
            }
            versions.sort_by_cached_key(|v| version_key(v));
            let default = manager.default_version()?;
            for v in versions {
                println!(
                    "{v}{}",
                    if default.as_deref() == Some(&v) {
                        " (default)"
                    } else {
                        ""
                    }
                );
            }
        }
        Commands::Download { version } => {
            let v = resolve(&version)?;
            let _lock = manager.lock()?;
            println!("{}", manager.download(&v)?.display());
        }
        Commands::Install { version } => {
            let v = resolve(&version)?;
            let _lock = manager.lock()?;
            manager.install(&v)?;
        }
        Commands::Use { version } => {
            let v = match version {
                Some(v) => {
                    valid_version(&v)?;
                    v
                }
                None => manager.effective()?,
            };
            let _lock = manager.lock()?;
            manager.select(&v)?;
        }
        Commands::Pin { version } => {
            valid_version(&version)?;
            let _lock = manager.lock()?;
            ensure!(
                manager.installed(&version),
                "Maven {version} is not installed"
            );
            manager.save(
                &env::current_dir()?.join(".maven-version"),
                format!("{version}\n").as_bytes(),
            )?;
            println!("Pinned Maven {version}");
        }
        Commands::Current => println!("{}", manager.effective()?),
        Commands::Uninstall { version } => {
            valid_version(&version)?;
            let _lock = manager.lock()?;
            if let Some(default) = manager.default_version()? {
                ensure!(
                    !default.eq_ignore_ascii_case(&version),
                    "Maven {version} is the default; select another version first"
                );
                ensure!(
                    fs::canonicalize(manager.install_path(&default))?
                        != fs::canonicalize(manager.install_path(&version))?,
                    "Maven {version} is the default; select another version first"
                );
            }
            let _version_lease = manager.version_lease(&version, true)?;
            ensure!(
                manager.installed(&version),
                "Maven {version} is not installed"
            );
            fs::remove_dir_all(manager.install_path(&version))?;
            println!("Uninstalled Maven {version}; cached download retained");
        }
        Commands::Exec {
            args,
            debug_launcher,
        } => return manager.run(args, debug_launcher),
        Commands::Init => {
            let _lock = manager.lock()?;
            manager.init()?;
        }
        Commands::Alias => {
            let _lock = manager.lock()?;
            manager.alias()?;
        }
        Commands::Doctor => {
            println!(
                "Storage: {}\nShims: {}",
                manager.root.display(),
                manager.root.join("bin").display()
            );
            match manager.effective() {
                Ok(v) => println!("Effective Maven: {v}"),
                Err(e) => println!("Selection: {e}"),
            }
            let found = env::var_os("PATH")
                .is_some_and(|p| env::split_paths(&p).any(|p| p == manager.root.join("bin")));
            println!(
                "Shims on PATH: {found}\nJava: install a JDK compatible with the selected Maven version"
            );
        }
    }
    Ok(0)
}
fn main() {
    let code = match execute(Cli::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e:#}");
            1
        }
    };
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions_reject_paths() {
        for v in [
            "../3.9.9",
            "3.9.9/../../bad",
            "3.9",
            "",
            "3.9.9;id",
            "3.9.9\\bad",
            "latest",
        ] {
            assert!(valid_version(v).is_err(), "{v}");
        }
    }
    #[test]
    fn versions_accept_releases() {
        for v in ["3.9.9", "4.0.0-rc-4", "3.10.0"] {
            valid_version(v).unwrap();
        }
    }
    #[test]
    fn versions_sort_numerically() {
        assert!(version_key("3.10.0") > version_key("3.9.9"));
        assert!(version_key("4.0.0") > version_key("4.0.0-rc-4"));
        assert!(version_key("4.0.0-alpha-12") > version_key("4.0.0-alpha-2"));
    }
    #[test]
    fn checksums_validate_content() {
        let mut f = tempfile::NamedTempFile::new().unwrap();
        f.write_all(b"hello").unwrap();
        let hash = format!("{:x}", Sha512::digest(b"hello"));
        assert!(checksum_matches(f.path(), &hash).unwrap());
        assert!(!checksum_matches(f.path(), &"0".repeat(128)).unwrap());
        assert!(checksum_matches(f.path(), "garbage").is_err());
    }
    #[test]
    fn bad_zip_does_not_escape() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("bad.zip");
        let mut zip = zip::ZipWriter::new(File::create(&archive).unwrap());
        zip.start_file("../escaped", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"bad").unwrap();
        zip.finish().unwrap();
        assert!(extract(&archive, &dir.path().join("out"), "3.9.9").is_err());
        assert!(!dir.path().join("escaped").exists());
    }
    #[test]
    fn lock_blocks_parallel_mutations() {
        let dir = tempfile::tempdir().unwrap();
        let manager = Manager::new(Some(dir.path().to_owned())).unwrap();
        let _lock = manager.lock().unwrap();
        assert!(manager.lock().is_err());
    }
}

#[cfg(test)]
mod archive_tests;
