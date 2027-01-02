use std::{
    fs, io,
    io::Read,
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

use dwight_sdk::apps::InstallVersion;
use sha2::{Digest, Sha256};

use super::plist::{self, Dict};

pub const ELOOP: i32 = 62;
const ENAMETOOLONG: i32 = 63;
const O_NONBLOCK: i32 = 4;

/// Far above any real one. Anything longer is cut off, which makes it damaged.
const MAX_PLIST: u64 = 8 << 20;

pub struct Bundle {
    pub id: String,
    pub name: String,
    pub keywords: Vec<String>,
    pub version: InstallVersion,
}

/// What identifies an installation and decides whether it may be launched.
pub struct Installation {
    pub id: String,
    pub version: InstallVersion,
    pub executable: PathBuf,
    info: Dict,
    resources: PathBuf,
}

/// `app` is the real path, free of links. `Ok(None)` if this is not an app the user can open.
pub fn inspect(app: &Path) -> io::Result<Option<Installation>> {
    // iOS apps on Apple silicon keep a flat bundle behind this link.
    let wrapped = app.join("WrappedBundle");
    let (info_path, resources, code) = if ok(fs::metadata(&wrapped))?.is_some() {
        (wrapped.join("Info.plist"), wrapped.clone(), wrapped.clone())
    } else {
        let contents = app.join("Contents");
        (
            contents.join("Info.plist"),
            contents.join("Resources"),
            contents.join("MacOS"),
        )
    };
    let Some(info) = read_plist(&info_path)? else {
        return Ok(None);
    };
    let executable = info.string("CFBundleExecutable").unwrap_or_default();
    if executable.is_empty() || info.flag("LSBackgroundOnly") {
        return Ok(None);
    }

    let mut hash = Sha256::new();
    let mut field = |bytes: &[u8]| {
        hash.update((bytes.len() as u64).to_be_bytes());
        hash.update(bytes);
    };
    field(app.as_os_str().as_encoded_bytes());
    let folder = fs::metadata(app)?;
    field(&folder.dev().to_be_bytes());
    field(&folder.ino().to_be_bytes());
    for key in ["CFBundleShortVersionString", "CFBundleVersion"] {
        field(info.string(key).unwrap_or_default().as_bytes());
    }
    // An installer may rewrite files without replacing the folder. ctime is left out because
    // macOS changes it when it clears the quarantine flag on first launch.
    let signature = info_path
        .with_file_name("_CodeSignature")
        .join("CodeResources");
    let executable = code.join(executable);
    for file in [&info_path, &executable, &signature] {
        match ok(fs::metadata(file))? {
            Some(file) => {
                field(&file.ino().to_be_bytes());
                field(&file.size().to_be_bytes());
                field(&file.mtime().to_be_bytes());
                field(&file.mtime_nsec().to_be_bytes());
            }
            None => field(b""),
        }
    }
    Ok(Some(Installation {
        id: info.string("CFBundleIdentifier").unwrap_or_default(),
        version: InstallVersion::from_digest(hash.finalize().into()),
        executable,
        info,
        resources,
    }))
}

/// Everything a listing needs, under the same conditions as [`inspect`].
pub fn read(app: &Path, stem: &str, languages: &[String]) -> io::Result<Option<Bundle>> {
    let Some(found) = inspect(app)? else {
        return Ok(None);
    };
    let info = &found.info;
    let own_names: Vec<_> = ["CFBundleDisplayName", "CFBundleName"]
        .iter()
        .filter_map(|key| info.string(key))
        .collect();
    // Like Finder, show a localized name only if the user has not renamed the bundle.
    let localized = if own_names.iter().any(|name| name == stem) {
        localized_name(&found.resources, languages)?
    } else {
        None
    };
    let name = localized.unwrap_or_else(|| stem.to_owned());
    let mut keywords: Vec<String> = Vec::new();
    for other in own_names.into_iter().chain([stem.to_owned()]) {
        if !other.is_empty() && other != name && !keywords.contains(&other) {
            keywords.push(other);
        }
    }
    Ok(Some(Bundle {
        id: found.id,
        name,
        keywords,
        version: found.version,
    }))
}

fn localized_name(resources: &Path, languages: &[String]) -> io::Result<Option<String>> {
    let table = read_plist(&resources.join("InfoPlist.loctable"))?;
    let mut available = table.as_ref().map_or_else(Vec::new, Dict::keys);
    for entry in ok(fs::read_dir(resources))?.into_iter().flatten() {
        if let Some(language) = entry?
            .file_name()
            .to_str()
            .and_then(|name| name.strip_suffix(".lproj"))
        {
            available.push(language.to_owned());
        }
    }
    available.sort();
    available.dedup();
    for language in plist::best_localizations(&available, languages) {
        let strings = match table.as_ref().and_then(|table| table.dict(&language)) {
            Some(strings) => Some(strings),
            None => read_plist(&resources.join(format!("{language}.lproj/InfoPlist.strings")))?,
        };
        let name = strings.and_then(|strings| {
            strings
                .string("CFBundleDisplayName")
                .or_else(|| strings.string("CFBundleName"))
        });
        if name.as_ref().is_some_and(|name| !name.is_empty()) {
            return Ok(name);
        }
    }
    Ok(None)
}

fn read_plist(path: &Path) -> io::Result<Option<Dict>> {
    // Sockets cannot be opened at all, which must not look like a fault of the disk.
    if !ok(fs::metadata(path))?.is_some_and(|file| file.is_file()) {
        return Ok(None);
    }
    // It may have been replaced since. Without this flag, opening a pipe would wait for a writer.
    let file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(O_NONBLOCK)
        .open(path);
    let Some(file) = ok(file)? else {
        return Ok(None);
    };
    if !file.metadata()?.is_file() {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    file.take(MAX_PLIST).read_to_end(&mut bytes)?;
    Ok(Dict::parse(&bytes))
}

/// Absent and forbidden are answers. Anything else means the scan cannot be trusted.
pub fn ok<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    use io::ErrorKind::{InvalidInput, NotADirectory, NotFound, PermissionDenied};
    let error = match result {
        Ok(value) => return Ok(Some(value)),
        Err(error) => error,
    };
    let absent = match error.raw_os_error() {
        Some(ELOOP | ENAMETOOLONG) => true,
        Some(_) => matches!(error.kind(), NotFound | NotADirectory | PermissionDenied),
        // A name from a damaged bundle contains a zero byte, so Rust never asked the system.
        None => error.kind() == InvalidInput,
    };
    if absent { Ok(None) } else { Err(error) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_absent_or_forbidden_files_are_ignored() {
        let ignored = |code| ok::<()>(Err(io::Error::from_raw_os_error(code))).is_ok();
        // ENOENT, ENOTDIR, EACCES, EPERM, ELOOP, ENAMETOOLONG.
        assert!([2, 20, 13, 1, 62, 63].into_iter().all(ignored));
        // EINTR, EIO, ENXIO, EMFILE, ETIMEDOUT, ESTALE.
        assert!(![4, 5, 6, 24, 60, 70].into_iter().any(ignored));
    }
}
