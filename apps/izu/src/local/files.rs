use super::{issue, Assets, Result};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

pub(super) const LIMIT: u64 = 256 * 1024;
const REQUIRED: [&str; 4] = ["module.toml", "models.json", "LICENSE", "NOTICE"];
const OPTIONAL: &str = "application.json";
static NEXT_STAGE: AtomicU64 = AtomicU64::new(0);

pub(super) fn read(path: &Path, location: &str) -> Result<Vec<u8>> {
    let inaccessible = || {
        issue(
            "INPUT_FILE",
            location,
            "Se requiere un archivo regular y local.",
        )
    };
    let entry = fs::symlink_metadata(path).map_err(|_| inaccessible())?;
    if !entry.is_file() {
        return Err(inaccessible());
    }
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let file = {
        use rustix::fs::{open, Mode, OFlags};
        File::from(
            open(
                path,
                OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK,
                Mode::empty(),
            )
            .map_err(|_| inaccessible())?,
        )
    };
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    let file = File::open(path).map_err(|_| inaccessible())?;
    let metadata = file.metadata().map_err(|_| inaccessible())?;
    if !metadata.is_file() {
        return Err(inaccessible());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if metadata.nlink() != 1 {
            return Err(inaccessible());
        }
    }
    let mut data = Vec::new();
    file.take(LIMIT + 1)
        .read_to_end(&mut data)
        .map_err(|_| inaccessible())?;
    if data.len() as u64 > LIMIT {
        return Err(issue(
            "INPUT_SIZE",
            location,
            "El archivo supera el límite de 256 KiB.",
        ));
    }
    Ok(data)
}

pub(super) fn module_path(root: &Path, relative: &Path, location: &str) -> Result<PathBuf> {
    let invalid = || {
        issue(
            "MODULE_PATH",
            location,
            "Use un directorio relativo dentro del proyecto, sin enlaces.",
        )
    };
    if relative.as_os_str().is_empty() {
        return Err(invalid());
    }
    let mut full = root.to_path_buf();
    for segment in relative.components() {
        let Component::Normal(segment) = segment else {
            return Err(invalid());
        };
        full.push(segment);
        if !fs::symlink_metadata(&full).is_ok_and(|entry| entry.is_dir()) {
            return Err(invalid());
        }
    }
    Ok(full)
}

pub(super) fn assets(path: &Path, location: &str) -> Result<Assets> {
    let inaccessible = || {
        issue(
            "MODULE_DIRECTORY",
            location,
            "No se pudo leer el directorio del módulo.",
        )
    };
    let mut files = Assets::new();
    for entry in fs::read_dir(path).map_err(|_| inaccessible())? {
        let entry = entry.map_err(|_| inaccessible())?;
        let name = entry.file_name();
        let Some(name) = name
            .to_str()
            .filter(|name| REQUIRED.contains(name) || *name == OPTIONAL)
        else {
            return Err(issue(
                "EXCLUDED_FILE",
                location,
                "El módulo contiene un archivo fuera de la lista permitida.",
            ));
        };
        let value = read(&entry.path(), name)?;
        if value
            .windows(b"PRIVATE KEY-----".len())
            .any(|slice| slice == b"PRIVATE KEY-----")
        {
            return Err(issue(
                "EXCLUDED_CONTENT",
                name,
                "Se detectó un marcador de clave privada.",
            ));
        }
        files.insert(name.into(), value);
    }
    if REQUIRED.iter().any(|name| !files.contains_key(*name)) {
        return Err(issue(
            "REQUIRED_FILES",
            location,
            "Se requieren module.toml, models.json, LICENSE y NOTICE.",
        ));
    }
    Ok(files)
}

struct Stage(PathBuf);

impl Stage {
    fn near(output: &Path) -> io::Result<Self> {
        if output.file_name().is_none() {
            return Err(io::Error::from(io::ErrorKind::InvalidInput));
        }
        let parent = output
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        loop {
            let number = NEXT_STAGE.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!(".izu-stage-{}-{number}", std::process::id()));
            let mut builder = fs::DirBuilder::new();
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            match builder.create(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn output_error(error: io::Error) -> super::Diagnostic {
    if error.kind() == io::ErrorKind::AlreadyExists {
        issue(
            "OUTPUT_EXISTS",
            "output",
            "El destino existe y se conservó.",
        )
    } else {
        issue(
            "OUTPUT_IO",
            "output",
            "No se pudo publicar el destino local.",
        )
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
    use rustix::fs::{renameat_with, RenameFlags, CWD};
    renameat_with(CWD, from, CWD, to, RenameFlags::NOREPLACE).map_err(Into::into)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn rename_new(_from: &Path, _to: &Path) -> io::Result<()> {
    Err(io::Error::from(io::ErrorKind::Unsupported))
}

pub(super) fn publish_directory(
    dest: &Path,
    generate: impl FnOnce(&Path) -> io::Result<()>,
) -> Result<()> {
    let stage = Stage::near(dest).map_err(output_error)?;
    let payload = stage.0.join("payload");
    fs::create_dir(&payload).map_err(output_error)?;
    generate(&payload).map_err(output_error)?;
    rename_new(&payload, dest).map_err(output_error)
}

pub(super) fn publish_file(dest: &Path, bytes: &[u8], replace: bool) -> Result<()> {
    let stage = Stage::near(dest).map_err(output_error)?;
    let path = stage.0.join("file");
    let mut file = File::create_new(&path).map_err(output_error)?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(output_error)?;
    drop(file);
    if replace {
        if fs::symlink_metadata(dest).is_ok_and(|entry| !entry.is_file()) {
            return Err(output_error(io::Error::from(io::ErrorKind::AlreadyExists)));
        }
        fs::rename(path, dest).map_err(output_error)
    } else {
        rename_new(&path, dest).map_err(output_error)
    }
}

// USTAR with an intentionally narrow vocabulary: fixed ASCII entry names, regular
// files no larger than LIMIT, mode 0644, numeric owner/group 0 and epoch mtime.
pub(super) fn write_archive(assets: &Assets, inventory: &[u8]) -> Vec<u8> {
    let mut archive = Vec::new();
    for (name, data) in assets
        .iter()
        .map(|(n, d)| (n.as_str(), d.as_slice()))
        .chain(std::iter::once(("izu-package.json", inventory)))
    {
        let mut header = [0u8; 512];
        header[..name.len()].copy_from_slice(name.as_bytes());
        header[100..108].copy_from_slice(b"0000644\0");
        header[108..116].copy_from_slice(b"0000000\0");
        header[116..124].copy_from_slice(b"0000000\0");
        header[124..136].copy_from_slice(format!("{:011o}\0", data.len()).as_bytes());
        header[136..148].copy_from_slice(b"00000000000\0");
        header[148..156].fill(b' ');
        header[156] = b'0';
        header[257..265].copy_from_slice(b"ustar\x0000");
        let checksum: u32 = header.iter().map(|b| u32::from(*b)).sum();
        header[148..156].copy_from_slice(format!("{checksum:06o}\0 ").as_bytes());
        archive.extend_from_slice(&header);
        archive.extend_from_slice(data);
        archive.resize(archive.len().next_multiple_of(512), 0);
    }
    archive.resize(archive.len() + 1024, 0);
    archive
}
