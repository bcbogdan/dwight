use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::sync::atomic::{AtomicU32, Ordering};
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
    let first = render(args);
    let second = render(args);
    let output = output_dir(name);
    fs::write(output.join("actual.png"), &first.png).unwrap();
    assert!(
        first.tree == second.tree,
        "{name}: two runs gave different trees"
    );
    if first.png != second.png {
        let images = (Image::decode(&first.png), Image::decode(&second.png));
        let difference = compare_images(&images.0, &images.1, &output);
        panic!("{name}: two runs gave different images: {difference:?}");
    }

    let reference = package_dir().join("scenes/reference").join(name);
    let update = env::var("DWIGHT_UPDATE_SCENES").is_ok_and(|value| value == "1");
    let images = compares_images();
    if update {
        assert!(
            !in_ci(),
            "{name}: CI compares references and never updates them"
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
    let expected = without_animation_clock(&expected);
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

pub fn render(args: &[&str]) -> Rendered {
    // Other builds ignore Rune's flags, so each test would open a real window and wait.
    if !cfg!(any(debug_assertions, feature = "keys-overlay")) {
        panic!("scene tests need a debug build or the keys-overlay feature");
    }
    // Tests run in parallel, in one process or several, so each render gets its own folder.
    static RENDERS: AtomicU32 = AtomicU32::new(0);
    let render = RENDERS.fetch_add(1, Ordering::Relaxed);
    let dir = temp_dir().join(format!("render-{}-{render}", process::id()));
    fs::create_dir_all(&dir).unwrap();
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
    let rendered = Rendered {
        tree: without_animation_clock(&fs::read_to_string(tree).unwrap()),
        png: fs::read(png).unwrap(),
    };
    fs::remove_dir_all(dir).unwrap();
    rendered
}

/// In a scripted overlay, Rune sometimes adds real elapsed time to the tree's `anim_t`, so equal
/// renders can differ there. The scene's own time, `t`, is still compared.
fn without_animation_clock(tree: &str) -> String {
    tree.split_inclusive('\n')
        .filter(|line| !line.starts_with("  \"anim_t\":"))
        .collect()
}

/// `target/scenes/<case>`, which CI uploads after a failure.
fn output_dir(name: &str) -> PathBuf {
    let dir = temp_dir().with_file_name("scenes").join(name);
    fs::create_dir_all(&dir).unwrap();
    // Left by an earlier failure, these would look like the latest result.
    for file in ["expected.png", "difference.png"] {
        let _ = fs::remove_file(dir.join(file));
    }
    dir
}

pub fn temp_dir() -> &'static Path {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
}

fn package_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn compares_images() -> bool {
    let supported =
        cfg!(all(target_os = "macos", target_arch = "aarch64")) && macos_major() == "15";
    // Otherwise a new runner image would silently skip the comparison.
    assert!(
        supported || !cfg!(target_os = "macos") || !in_ci(),
        "CI must compare images on macOS 15 on Apple silicon"
    );
    supported
}

fn in_ci() -> bool {
    env::var_os("CI").is_some()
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
