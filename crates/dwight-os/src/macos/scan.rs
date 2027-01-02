use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
    fs, io,
    os::unix::fs::{DirEntryExt, MetadataExt},
    path::{Path, PathBuf},
};

use dwight_sdk::apps::{AppTarget, InstalledApp};

use super::{
    bundle::{self, ok},
    launch::{Place, Places},
    watch::{Plan, resolve},
};
use crate::app_id;

/// How far to search below a linked folder. Homebrew packages keep apps at most
/// this deep, and a link to a whole disk must not be walked on every scan.
const MAX_DEPTH_BELOW_LINK: usize = 5;

#[derive(Clone)]
pub struct Root {
    /// How the root is spelled in IDs and shown to the user.
    pub name: &'static str,
    pub path: PathBuf,
}

/// The real roots, or the same layout below the absolute path `prefix`, with its `Home` as the home
/// folder. IDs and locations are the same either way.
pub fn roots(prefix: Option<&Path>) -> Vec<Root> {
    let at =
        |path: &str| prefix.map_or_else(|| PathBuf::from(path), |prefix| prefix.join(&path[1..]));
    let home = match prefix {
        Some(prefix) => Some(prefix.join("Home")),
        None => std::env::home_dir(),
    };
    let fixed = ["/Applications", "/System/Applications"].map(|name| Root {
        name,
        path: at(name),
    });
    let finder = "/System/Library/CoreServices/Finder.app";
    fixed
        .into_iter()
        .chain(home.map(|home| Root {
            name: "~/Applications",
            path: home.join("Applications"),
        }))
        .chain([Root {
            name: finder,
            path: at(finder),
        }])
        .collect()
}

struct Folder {
    root: usize,
    name: String,
    /// The real path, so that a link changing during the scan cannot mix two targets.
    path: PathBuf,
    is_root: bool,
    /// Levels below the first linked folder, or `None` if no link led here.
    below_link: Option<usize>,
}

struct Found {
    links: usize,
    root: usize,
    name: String,
    path: PathBuf,
}

impl Found {
    /// The first path to a bundle in this order gives it its ID.
    fn order(&self, other: &Self) -> Ordering {
        (self.links, self.root)
            .cmp(&(other.links, other.root))
            .then_with(|| self.name.split('/').cmp(other.name.split('/')))
    }
}

pub struct Scan {
    pub apps: Vec<InstalledApp>,
    pub places: Places,
    pub plan: Plan,
    /// Folders left out because they are too far below a linked folder.
    pub too_deep: usize,
}

/// What to watch before the first scan has found any links.
pub fn root_plan(roots: &[Root]) -> io::Result<Plan> {
    let mut plan = Plan::default();
    let mut chains = Vec::new();
    for root in roots {
        let (target, links) = resolve(&root.path)?;
        if is_app(root.name) {
            plan.bundles.insert(target);
        } else {
            plan.roots.insert(target.clone());
            plan.folders.insert(target);
        }
        chains.extend(links);
    }
    plan.add_links(chains);
    Ok(plan)
}

pub fn scan(
    roots: &[Root],
    languages: &[String],
    cancelled: &dyn Fn() -> bool,
) -> io::Result<Scan> {
    let mut plan = root_plan(roots)?;
    let mut above_roots = HashSet::new();
    for folder in plan.roots.iter().flat_map(|root| root.ancestors().skip(1)) {
        if let Some(meta) = ok(fs::metadata(folder))? {
            above_roots.insert((meta.dev(), meta.ino()));
        }
    }
    let mut found = Vec::new();
    let mut level = Vec::new();
    for (index, root) in roots.iter().enumerate() {
        let (name, path) = (root.name.to_owned(), resolve(&root.path)?.0);
        if is_app(root.name) {
            found.push(Found {
                links: 0,
                root: index,
                name,
                path,
            });
        } else {
            level.push(Folder {
                root: index,
                name,
                path,
                is_root: true,
                below_link: None,
            });
        }
    }

    // Everything reachable without a link is searched first, then everything behind one link, and so
    // on. An alias can then never hide the real path, whatever order folders are read in.
    let mut visited: HashMap<(u64, u64), Option<usize>> = HashMap::new();
    let mut too_deep = HashSet::new();
    let mut links = 0;
    while !level.is_empty() {
        level.sort_by(|a, b| {
            a.root
                .cmp(&b.root)
                .then_with(|| a.name.split('/').cmp(b.name.split('/')))
        });
        let mut behind_links = Vec::new();
        let mut stack: Vec<_> = level.into_iter().rev().collect();
        while let Some(folder) = stack.pop() {
            if cancelled() {
                return Err(io::ErrorKind::Interrupted.into());
            }
            let is_root = folder.is_root;
            let meta = match fs::metadata(&folder.path) {
                Err(error) if is_root && error.kind() == io::ErrorKind::PermissionDenied => {
                    return Err(error);
                }
                meta => ok(meta)?,
            };
            let Some(meta) = meta.filter(|meta| meta.is_dir()) else {
                continue;
            };
            // Again only if more of it can be searched this time. `None` orders before any depth.
            let seen = visited.get(&(meta.dev(), meta.ino()));
            if seen.is_some_and(|seen| *seen <= folder.below_link) {
                continue;
            }
            visited.insert((meta.dev(), meta.ino()), folder.below_link);
            let inner_depth = folder.below_link.map(|depth| depth + 1);
            let at_limit = inner_depth.is_some_and(|depth| depth > MAX_DEPTH_BELOW_LINK);
            let entries = match fs::read_dir(&folder.path) {
                Err(error) if is_root && error.kind() == io::ErrorKind::PermissionDenied => {
                    return Err(error);
                }
                entries => ok(entries)?,
            };
            let mut inner = Vec::new();
            for entry in entries.into_iter().flatten() {
                let entry = entry?;
                let name = entry.file_name();
                let Some(name) = name.to_str().filter(|name| !name.starts_with('.')) else {
                    continue;
                };
                let Some(kind) = ok(entry.file_type())? else {
                    continue;
                };
                let path = entry.path();
                let child = format!("{}/{name}", folder.name);
                if kind.is_symlink() {
                    let Some((target, chain)) = ok(resolve(&path))? else {
                        continue;
                    };
                    let meta = ok(fs::metadata(&target))?;
                    // By text for the two halves of the startup disk, and by identity for links
                    // spelled in another case.
                    let above_root = plan.roots.iter().any(|root| root.starts_with(&target))
                        || meta
                            .as_ref()
                            .is_some_and(|meta| above_roots.contains(&(meta.dev(), meta.ino())));
                    if above_root {
                        continue;
                    }
                    if is_app(name) {
                        plan.add_links(chain);
                        plan.bundles.insert(target.clone());
                        found.push(Found {
                            links: links + 1,
                            root: folder.root,
                            name: child,
                            path: target,
                        });
                    } else if meta.as_ref().is_none_or(|meta| meta.is_dir())
                        && !is_package(&target)?
                    {
                        if at_limit {
                            too_deep.extend(meta.map(|meta| (meta.dev(), meta.ino())));
                            continue;
                        }
                        // Watched even while the target is missing, so that it is noticed later.
                        plan.add_links(chain);
                        plan.folders.insert(target.clone());
                        behind_links.push(Folder {
                            root: folder.root,
                            name: child,
                            path: target,
                            is_root: false,
                            below_link: Some(inner_depth.unwrap_or(0)),
                        });
                    }
                } else if kind.is_dir() {
                    if is_app(name) {
                        found.push(Found {
                            links,
                            root: folder.root,
                            name: child,
                            path,
                        });
                    } else if !is_package(&path)? {
                        if at_limit {
                            too_deep.insert((meta.dev(), entry.ino()));
                            continue;
                        }
                        inner.push(Folder {
                            root: folder.root,
                            name: child,
                            path,
                            is_root: false,
                            below_link: inner_depth,
                        });
                    }
                }
            }
            inner.sort_by(|a, b| b.name.cmp(&a.name));
            stack.extend(inner);
        }
        level = behind_links;
        links += 1;
    }

    found.sort_by(Found::order);
    let mut bundles = HashSet::new();
    let mut ids = HashSet::new();
    let mut apps = Vec::new();
    let mut places = Places::new();
    for app in found {
        if cancelled() {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let Some(meta) = ok(fs::metadata(&app.path))?.filter(|meta| meta.is_dir()) else {
            continue;
        };
        if !bundles.insert((meta.dev(), meta.ino())) {
            continue;
        }
        let (folder, file) = app.name.rsplit_once('/').expect("names start with a root");
        let stem = &file[..file.len() - 4];
        let Some(Some(bundle)) = ok(bundle::read(&app.path, stem, languages))? else {
            continue;
        };
        let id = app_id::derive(&bundle.id, &app.name);
        // Only names that differ in Unicode form alone collide, which needs a foreign volume.
        if !ids.insert(id.clone()) {
            continue;
        }
        let root = &roots[app.root];
        let below_root = app.name[root.name.len()..].trim_start_matches('/');
        places.insert(
            id.clone(),
            Place {
                name: app.name.clone(),
                root: root.path.clone(),
                below_root: below_root.into(),
                bundle_id: bundle.id,
            },
        );
        let location = folder
            .split('/')
            .map(|part| part.strip_suffix(".localized").unwrap_or(part));
        apps.push((
            InstalledApp {
                target: AppTarget {
                    id,
                    version: bundle.version,
                },
                name: bundle.name,
                keywords: bundle.keywords,
                location: location.collect::<Vec<_>>().join("/"),
            },
            app.name,
        ));
    }

    let mut shown = HashMap::new();
    for (app, _) in &apps {
        *shown
            .entry((app.name.clone(), app.location.clone()))
            .or_insert(0) += 1;
    }
    let apps = apps
        .into_iter()
        .map(|(mut app, path)| {
            if shown[&(app.name.clone(), app.location.clone())] > 1 {
                app.location = path;
            }
            app
        })
        .collect();
    too_deep.retain(|folder| !visited.contains_key(folder));
    Ok(Scan {
        apps,
        places,
        plan,
        too_deep: too_deep.len(),
    })
}

pub fn is_app(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("app"))
}

/// Finder shows these as files, so an app inside one is a helper.
fn is_package(folder: &Path) -> io::Result<bool> {
    Ok(is_app(&folder.to_string_lossy())
        || folder
            .extension()
            .is_some_and(|extension| extension == "framework")
        || ok(fs::metadata(folder.join("Contents/Info.plist")))?.is_some())
}
