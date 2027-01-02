//! What to watch for a given scan, and which events matter.

use super::{bundle::ELOOP, scan::is_app};

use std::{
    collections::{BTreeSet, VecDeque},
    fs, io,
    os::unix::fs::MetadataExt,
    path::{Component, Path, PathBuf},
};

/// A symlink on the way to a folder or bundle that the scan used.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Link {
    pub parent: PathBuf,
    pub path: PathBuf,
    pub target: PathBuf,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// The real app folders.
    pub roots: BTreeSet<PathBuf>,
    /// Folders to search for apps: the roots and the targets of folder links.
    pub folders: BTreeSet<PathBuf>,
    /// Bundles that are links or roots themselves. Their names need not end in `.app`.
    pub bundles: BTreeSet<PathBuf>,
    links: BTreeSet<Link>,
}

impl Plan {
    /// Leaves out links whose folder contains a root, such as `/` or the home folder. Watching is
    /// recursive, so those would wake Dwight all the time.
    pub fn add_links(&mut self, links: Vec<Link>) {
        let roots = &self.roots;
        let quiet = |link: &Link| {
            link.parent != Path::new("/")
                && !roots
                    .iter()
                    .any(|root| *root != link.parent && root.starts_with(&link.parent))
        };
        self.links.extend(links.into_iter().filter(quiet));
    }

    pub fn paths(&self) -> BTreeSet<&Path> {
        let folders = self.folders.iter().chain(&self.bundles);
        folders
            .chain(self.links.iter().map(|link| &link.parent))
            .map(PathBuf::as_path)
            .collect()
    }

    /// Whether a change directly in the folder `path` matters or, with `anywhere_below`, one at any
    /// depth in it.
    pub fn is_relevant(&self, path: &Path, anywhere_below: bool) -> bool {
        // Events may use either spelling. One that neither explains must not hide a change.
        let spellings = [Some(path.to_owned()), without_firmlink(path)];
        let mut answers = spellings
            .iter()
            .flatten()
            .filter_map(|path| self.explain(path, anywhere_below));
        answers
            .next()
            .is_none_or(|first| first || answers.any(|other| other))
    }

    /// `None` if `path` is in nothing this plan watches.
    fn explain(&self, path: &Path, anywhere_below: bool) -> Option<bool> {
        if anywhere_below && self.paths().iter().any(|watched| watched.starts_with(path)) {
            return Some(true);
        }
        let in_folders = self.folders.iter().map(|folder| (folder, false));
        let in_bundles = self.bundles.iter().map(|bundle| (bundle, true));
        let mut known = false;
        for (tree, in_bundle) in in_folders.chain(in_bundles) {
            if let Ok(inner) = path.strip_prefix(tree) {
                known = true;
                if matters(inner, in_bundle) {
                    return Some(true);
                }
            }
        }
        for link in &self.links {
            // The event does not say which entry changed, and the folder may be a busy one.
            if path == link.parent && !fs::read_link(&link.path).is_ok_and(|now| now == link.target)
            {
                return Some(true);
            }
            known |= path.starts_with(&link.parent);
        }
        known.then_some(false)
    }
}

fn matters(inner: &Path, in_bundle: bool) -> bool {
    let mut parts = inner
        .components()
        .map(|part| part.as_os_str().to_str().unwrap_or("?"));
    if !in_bundle {
        loop {
            match parts.next() {
                None => return true,
                Some(part) if part.starts_with('.') => return false,
                Some(part) if is_app(part) => break,
                Some(_) => {}
            }
        }
    }
    // The folders holding the files that decide the version and name.
    match parts.collect::<Vec<_>>()[..] {
        [] | ["Contents" | "Wrapper"] | ["Contents", "MacOS" | "_CodeSignature"] => true,
        ["Contents", "Resources"] => true,
        ["Contents", "Resources", folder] => folder.ends_with(".lproj"),
        ["Wrapper", app] | ["Wrapper", app, "_CodeSignature"] => is_app(app),
        ["Wrapper", app, folder] => is_app(app) && folder.ends_with(".lproj"),
        _ => false,
    }
}

/// `/Applications` for `/System/Volumes/Data/Applications`, which is usually the same folder.
fn without_firmlink(path: &Path) -> Option<PathBuf> {
    let rest = path.strip_prefix("/System/Volumes/Data").ok()?;
    Some(Path::new("/").join(rest))
}

/// Prefers the short spelling where both lead to the same folder.
fn usual_spelling(path: PathBuf) -> PathBuf {
    let identity = |path: &Path| fs::metadata(path).ok().map(|meta| (meta.dev(), meta.ino()));
    match without_firmlink(&path) {
        Some(short) if identity(&short).is_some_and(|short| identity(&path) == Some(short)) => {
            short
        }
        _ => path,
    }
}

/// Follows every symlink by hand to learn where each one is. Missing parts are kept as written.
pub fn resolve(path: &Path) -> io::Result<(PathBuf, Vec<Link>)> {
    let mut links = Vec::new();
    let mut real = PathBuf::from("/");
    let mut rest: VecDeque<PathBuf> = parts(path);
    while let Some(part) = rest.pop_front() {
        if part.as_os_str() == ".." {
            // Like the system, refuse to step back out of a folder that does not exist.
            if !fs::metadata(&real)?.is_dir() {
                return Err(io::ErrorKind::NotADirectory.into());
            }
            real.pop();
            continue;
        }
        let next = real.join(&part);
        match fs::read_link(&next) {
            Ok(target) => {
                if links.len() == 40 {
                    return Err(io::Error::from_raw_os_error(ELOOP));
                }
                for part in parts(&target).into_iter().rev() {
                    rest.push_front(part);
                }
                links.push(Link {
                    parent: usual_spelling(real.clone()),
                    path: next,
                    target: target.clone(),
                });
                if target.is_absolute() {
                    real = PathBuf::from("/");
                }
            }
            // EINVAL: it is not a symlink.
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::InvalidInput
                        | io::ErrorKind::NotFound
                        | io::ErrorKind::NotADirectory
                ) =>
            {
                real = next
            }
            Err(error) => return Err(error),
        }
    }
    Ok((usual_spelling(real), links))
}

fn parts(path: &Path) -> VecDeque<PathBuf> {
    path.components()
        .filter(|part| matches!(part, Component::Normal(_) | Component::ParentDir))
        .map(|part| part.as_os_str().into())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_churn_that_cannot_change_a_version_is_ignored() {
        let plan = Plan {
            folders: ["/Applications".into()].into(),
            bundles: ["/opt/x/unusual".into()].into(),
            ..Plan::default()
        };
        for path in [
            "/Applications/",
            "/Applications/Tools",
            "/Applications/A.app",
            "/Applications/A.app/Contents/",
            "/Applications/A.app/Contents/MacOS",
            "/Applications/A.app/Contents/_CodeSignature",
            "/opt/x/unusual/Contents",
            "/System/Volumes/Data/Applications/Tools",
            "/elsewhere",
            "/Applications/A.app/Contents/Resources",
            "/Applications/A.app/Contents/Resources/de.lproj",
            "/Applications/A.app/Wrapper/B.app/de.lproj",
            "/Applications/A.app/Wrapper/B.app",
        ] {
            assert!(plan.is_relevant(Path::new(path), false), "{path}");
        }
        for path in [
            "/Applications/A.app/Contents/Resources/cache",
            "/Applications/A.app/Contents/Frameworks/H.app/Contents",
            "/Applications/.tmp/A.app",
            "/opt/x/unusual/Contents/Resources/cache",
            "/System/Volumes/Data/Applications/A.app/Contents/Resources/x",
        ] {
            assert!(!plan.is_relevant(Path::new(path), false), "{path}");
        }
        let churn = Path::new("/Applications/A.app/Contents/Resources/cache");
        assert!(!plan.is_relevant(churn, true));
    }

    #[test]
    fn merged_events_above_a_watched_bundle_matter() {
        let link = Link {
            parent: "/opt".into(),
            path: "/".into(),
            target: PathBuf::new(),
        };
        let bundles = ["/opt/v1/Linked.app".into()].into();
        let mut plan = Plan {
            bundles,
            ..Plan::default()
        };
        plan.add_links(vec![link]);
        assert!(!plan.is_relevant(Path::new("/opt/other"), true));
        assert!(!plan.is_relevant(Path::new("/opt/v1"), false));
        assert!(plan.is_relevant(Path::new("/opt/v1"), true));
    }

    #[test]
    fn folders_above_a_root_are_not_watched_for_links() {
        let link = |parent: &str| Link {
            parent: parent.into(),
            path: "/p".into(),
            target: "/t".into(),
        };
        let mut plan = Plan {
            roots: ["/Users/demo/Applications".into()].into(),
            ..Plan::default()
        };
        plan.add_links(
            [
                "/",
                "/Users/demo",
                "/Users/demo/Applications",
                "/opt/linked",
            ]
            .map(link)
            .into(),
        );
        let paths: Vec<_> = plan.paths().into_iter().collect();
        assert_eq!(
            paths,
            [
                Path::new("/Users/demo/Applications"),
                Path::new("/opt/linked")
            ]
        );
    }
}
