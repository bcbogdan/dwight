use std::fs::File;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

use crate::compare::{Image, compare_images, compare_trees};

/// Text is rasterized by the OS, so reference images hold for one system: CI's `macos-15`.
const IMAGE_FILE: &str = "macos-15.png";

pub struct Rendered {
    pub tree: String,
    pub png: Vec<u8>,
}

/// Renders `args` twice, requires equal results and compares them with the references for `name`.
pub fn check(name: &str, args: &[&str]) {
    let output = OutputDir::for_case(name);
    let first = render(&output.join("first"), args);
    let second = render(&output.join("second"), args);
    assert!(
        first.tree == second.tree,
        "{name}: two runs gave different trees"
    );
    assert!(
        first.png == second.png,
        "{name}: two runs gave different images"
    );

    let reference = package_dir().join("scenes/reference").join(name);
    let update = env::var("DWIGHT_UPDATE_SCENES").is_ok_and(|value| value == "1");
    let images = compares_images();
    if update {
        assert!(
            !images_required(),
            "{name}: cannot update references while images are required"
        );
        fs::create_dir_all(&reference).unwrap();
        fs::write(reference.join("tree.json"), &first.tree).unwrap();
        if images {
            fs::write(reference.join(IMAGE_FILE), &first.png).unwrap();
        } else {
            eprintln!("{name}: updated the tree only; images need macOS 15 on Apple silicon");
        }
        return;
    }

    let mut failures = Vec::new();
    let expected = fs::read_to_string(reference.join("tree.json"))
        .unwrap_or_else(|error| panic!("{name}: no reference tree ({error}); see README.md"));
    failures.extend(compare_trees(&expected, &first.tree).err());
    if images {
        let expected = fs::read(reference.join(IMAGE_FILE))
            .unwrap_or_else(|error| panic!("{name}: no reference image ({error}); see README.md"));
        let images = (Image::decode(&expected), Image::decode(&first.png));
        failures.extend(compare_images(&images.0, &images.1, &output).err());
    } else {
        eprintln!("{name}: image not compared; that needs macOS 15 on Apple silicon");
    }
    assert!(failures.is_empty(), "{name}: {}", failures.join("\n"));
}

pub fn render(dir: &Path, args: &[&str]) -> Rendered {
    // Other builds ignore Rune's flags, so each test would open a real window and wait.
    if !cfg!(any(debug_assertions, feature = "keys-overlay")) {
        panic!("scene tests need a debug build or the keys-overlay feature");
    }
    fs::create_dir_all(dir).unwrap();
    let (tree, png) = (dir.join("tree.json"), dir.join("image.png"));
    let mut command = Command::new(env!("CARGO_BIN_EXE_dwight-ui"));
    command
        .current_dir(package_dir())
        .args(args)
        .arg("--settle");
    command.arg("--tree").arg(&tree).arg("--snap").arg(&png);
    command.env("LC_ALL", "en_US.UTF-8");
    // Rune reads text scale, contrast and renderer overrides from these.
    for (key, _) in env::vars_os() {
        if key.to_string_lossy().starts_with("RUNE_") {
            command.env_remove(key);
        }
    }
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Rendered {
        tree: fs::read_to_string(tree).unwrap(),
        png: fs::read(png).unwrap(),
    }
}

/// An emptied folder that no other test process can use until this is dropped.
pub struct OutputDir {
    path: PathBuf,
    _lock: File,
}

impl OutputDir {
    /// `target/scenes/<case>`, which CI uploads after a failure.
    fn for_case(name: &str) -> Self {
        Self::open(temp_dir().with_file_name("scenes").join(name), name)
    }

    /// For tests of the comparison itself, whose differences are not real failures.
    pub fn for_self_test(name: &str) -> Self {
        Self::open(temp_dir().join(name), name)
    }

    fn open(path: PathBuf, name: &str) -> Self {
        let lock = temp_dir().join(format!("{}.lock", name.replace('/', "-")));
        let lock = File::create(lock).unwrap();
        lock.lock().unwrap();
        if path.exists() {
            fs::remove_dir_all(&path).unwrap();
        }
        fs::create_dir_all(&path).unwrap();
        Self { path, _lock: lock }
    }
}

impl Deref for OutputDir {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.path
    }
}

fn temp_dir() -> &'static Path {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
}

fn package_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn compares_images() -> bool {
    let supported =
        cfg!(all(target_os = "macos", target_arch = "aarch64")) && macos_major() == "15";
    assert!(
        supported || !images_required(),
        "DWIGHT_REQUIRE_SCENE_IMAGES is set, but this is not macOS 15 on Apple silicon"
    );
    supported
}

/// CI sets this on the image job, so a new runner image cannot silently skip the comparison.
fn images_required() -> bool {
    env::var_os("DWIGHT_REQUIRE_SCENE_IMAGES").is_some_and(|value| !value.is_empty())
}

fn macos_major() -> String {
    let output = Command::new("sw_vers")
        .arg("-productVersion")
        .output()
        .unwrap();
    let version = String::from_utf8(output.stdout).unwrap();
    version
        .split('.')
        .next()
        .unwrap_or_default()
        .trim()
        .to_owned()
}
