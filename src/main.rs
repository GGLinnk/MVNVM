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
    process::{Command, ExitCode},
    time::Duration,
};

const REPOSITORY: &str = "https://repo.maven.apache.org/maven2/org/apache/maven/apache-maven";
const MAX_ARCHIVE: u64 = 128 * 1024 * 1024;
const MAX_EXTRACTED: u64 = 512 * 1024 * 1024;

#[derive(Parser)]
#[command(
    version,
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
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<OsString>,
    },
    /// Create mvn/mvnDebug shims; prints the directory to add to PATH.
    Init,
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
            && parts
                .iter()
                .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())),
        "Expected a Maven version such as 3.9.9"
    );
    ensure!(
        version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-'),
        "Invalid Maven version"
    );
    Ok(())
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

/// Reject traversal, symlinks and unexpected top-level files before writing anything.
fn extract(archive: &Path, destination: &Path, version: &str) -> Result<()> {
    let mut zip = zip::ZipArchive::new(File::open(archive)?)?;
    let prefix = format!("apache-maven-{version}");
    let mut total = 0u64;
    ensure!(zip.len() <= 20000, "Archive contains too many entries");
    for i in 0..zip.len() {
        let entry = zip.by_index(i)?;
        let path = entry.enclosed_name().context("Unsafe ZIP path")?;
        ensure!(
            !entry.name().contains('\\') && !entry.name().contains(':'),
            "Unsafe ZIP path"
        );
        ensure!(
            matches!(path.components().next(), Some(Component::Normal(p)) if p == prefix.as_str()),
            "Unexpected archive root"
        );
        ensure!(!entry.is_symlink(), "ZIP symlinks are not supported");
        total = total
            .checked_add(entry.size())
            .context("Archive size overflow")?;
        ensure!(
            total <= MAX_EXTRACTED,
            "Extracted archive exceeds size limit"
        );
    }
    zip.extract(destination)?;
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
            .unwrap_or(
                dirs::home_dir()
                    .context("Cannot find home directory; set MVNVM_HOME")?
                    .join(".local/maven"),
            );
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
        match fs::read_to_string(self.root.join("default")) {
            Ok(v) => {
                let v = v.trim();
                valid_version(v)?;
                Ok(Some(v.into()))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
    fn effective(&self) -> Result<String> {
        let cwd = env::current_dir()?;
        for dir in cwd.ancestors() {
            let pin = dir.join(".maven-version");
            match fs::read_to_string(&pin) {
                Ok(v) => {
                    let v = v.trim();
                    valid_version(v).with_context(|| format!("Invalid pin: {}", pin.display()))?;
                    ensure!(
                        self.installed(v),
                        "Maven {v} pinned by {} is not installed; run `mvnvm install {v}`",
                        pin.display()
                    );
                    return Ok(v.into());
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => return Err(e).with_context(|| format!("Cannot read {}", pin.display())),
            }
        }
        let v = self
            .default_version()?
            .context("No version selected. Run `mvnvm use <version>`")?;
        ensure!(self.installed(&v), "Selected Maven {v} is not installed");
        Ok(v)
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
                    "#!/bin/sh\n{} --home {} exec {}\"$@\"\n",
                    shell_quote(exe.as_os_str())?,
                    shell_quote(self.root.as_os_str())?,
                    if debug { "--mvnvm-debug " } else { "" }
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
                        "@echo off\r\n\"{exe}\" --home \"{root}\" exec {}%*\r\n",
                        if debug { "--mvnvm-debug " } else { "" }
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
        Ok(())
    }
    fn run(&self, mut args: Vec<OsString>) -> Result<u8> {
        fs::create_dir_all(&self.root)?;
        let lease = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(self.root.join(".lock"))?;
        FileExt::try_lock_shared(&lease).context("Another MVNVM operation is running")?;
        let debug = args.first().is_some_and(|a| a == "--mvnvm-debug");
        if debug {
            args.remove(0);
        }
        let v = self.effective()?;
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
        Ok(status
            .code()
            .and_then(|c| u8::try_from(c).ok())
            .unwrap_or(1))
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

fn execute(cli: Cli) -> Result<u8> {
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
            ensure!(
                manager.installed(&version),
                "Maven {version} is not installed"
            );
            let _lock = manager.lock()?;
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
            ensure!(
                manager.default_version()?.as_deref() != Some(&version),
                "Maven {version} is the default; select another version first"
            );
            ensure!(
                manager.installed(&version),
                "Maven {version} is not installed"
            );
            fs::remove_dir_all(manager.install_path(&version))?;
            println!("Uninstalled Maven {version}; cached download retained");
        }
        Commands::Exec { args } => return manager.run(args),
        Commands::Init => {
            let _lock = manager.lock()?;
            manager.init()?;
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
fn main() -> ExitCode {
    match execute(Cli::parse()) {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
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
