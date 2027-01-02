use std::fs;
use std::path::Path;

use rune_codecs::DecodeLimits;
use rune_codecs::png::{decode_rgba8, encode_rgba8};

#[derive(Clone)]
pub struct Image {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl Image {
    pub fn decode(png: &[u8]) -> Self {
        let image = decode_rgba8(png, DecodeLimits::default()).unwrap();
        Self {
            width: image.info.width,
            height: image.info.height,
            rgba: image.pixels,
        }
    }

    fn pixel(&self, x: u32, y: u32) -> Option<&[u8]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let start = (y as usize * self.width as usize + x as usize) * 4;
        Some(&self.rgba[start..start + 4])
    }

    fn save(&self, path: &Path) {
        fs::write(
            path,
            encode_rgba8(self.width, self.height, &self.rgba).unwrap(),
        )
        .unwrap();
    }
}

/// On any difference, saves `expected.png`, `actual.png` and `difference.png` in `output`.
/// The last marks each changed pixel red on black.
pub fn compare_images(expected: &Image, actual: &Image, output: &Path) -> Result<(), String> {
    let (width, height) = (
        expected.width.max(actual.width),
        expected.height.max(actual.height),
    );
    let mut changed = 0;
    let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
    for y in 0..height {
        for x in 0..width {
            let differs = expected.pixel(x, y) != actual.pixel(x, y);
            changed += usize::from(differs);
            rgba.extend(if differs {
                [255, 0, 0, 255]
            } else {
                [0, 0, 0, 255]
            });
        }
    }
    if changed == 0 {
        return Ok(());
    }
    expected.save(&output.join("expected.png"));
    actual.save(&output.join("actual.png"));
    Image {
        width,
        height,
        rgba,
    }
    .save(&output.join("difference.png"));
    Err(format!(
        "{changed} of {} pixels differ; see {}",
        width * height,
        output.display()
    ))
}

/// Passes if `actual` equals any reference exactly. Otherwise reports against the closest one.
pub fn compare_references(
    references: &[(&str, Image)],
    actual: &Image,
    output: &Path,
) -> Result<(), String> {
    let (file, closest) = references
        .iter()
        .min_by_key(|(_, image)| changed_pixels(image, actual))
        .expect("at least one reference");
    compare_images(closest, actual, output).map_err(|error| format!("{file}: {error}"))
}

fn changed_pixels(a: &Image, b: &Image) -> usize {
    let (width, height) = (a.width.max(b.width), a.height.max(b.height));
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .filter(|&(x, y)| a.pixel(x, y) != b.pixel(x, y))
        .count()
}

pub fn compare_trees(expected: &str, actual: &str) -> Result<(), String> {
    if expected == actual {
        return Ok(());
    }
    let line = expected
        .lines()
        .zip(actual.lines())
        .take_while(|(a, b)| a == b)
        .count();
    let at = |tree: &str| {
        tree.lines()
            .nth(line)
            .unwrap_or("end of file")
            .trim()
            .to_owned()
    };
    Err(format!(
        "tree.json differs at line {}: expected `{}`, got `{}`",
        line + 1,
        at(expected),
        at(actual)
    ))
}

/// Outside the folder CI uploads, since these differences are not real failures.
fn self_test_dir(name: &str) -> std::path::PathBuf {
    let dir = crate::render::temp_dir().join(format!("{name}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn one_changed_pixel_fails_and_saves_three_images() {
    use crate::render::render;

    let output = self_test_dir("one-changed-pixel");
    let expected = Image::decode(&render(&["--scene", "shell/field"]).png);
    assert_eq!(compare_images(&expected, &expected, &output), Ok(()));
    assert!(!output.join("difference.png").exists());

    let mut actual = expected.clone();
    actual.rgba[0] ^= 1;
    let error = compare_images(&expected, &actual, &output).unwrap_err();
    assert!(error.starts_with("1 of "), "{error}");

    let saved = |file| Image::decode(&fs::read(output.join(file)).unwrap());
    assert!(saved("expected.png").rgba == expected.rgba);
    assert!(saved("actual.png").rgba == actual.rgba);
    let difference = saved("difference.png");
    assert_eq!(difference.pixel(0, 0), Some(&[255, 0, 0, 255][..]));
    assert_eq!(difference.pixel(1, 0), Some(&[0, 0, 0, 255][..]));
    fs::remove_dir_all(output).unwrap();
}

#[test]
fn one_step_from_every_reference_fails() {
    let image = |height: u32, alpha: u8| {
        let mut rgba = vec![9; 8 * height as usize];
        rgba[3] = alpha;
        Image {
            width: 2,
            height,
            rgba,
        }
    };
    let output = self_test_dir("one-step");
    let references = [("mac.png", image(2, 56)), ("github.png", image(2, 55))];
    for (_, reference) in &references {
        assert_eq!(compare_references(&references, reference, &output), Ok(()));
    }
    assert!(!output.join("difference.png").exists());

    let mut elsewhere = image(2, 55);
    elsewhere.rgba[4] += 1;
    for (actual, error) in [
        (image(2, 57), "mac.png: 1 of 4 "),
        (image(2, 54), "mac.png: 1 of 4 "),
        (elsewhere, "github.png: 1 of 4 "),
        (image(3, 55), "github.png: 2 of 6 "),
    ] {
        let result = compare_references(&references, &actual, &output).unwrap_err();
        assert!(result.starts_with(error), "{result}");
        for file in ["expected.png", "actual.png", "difference.png"] {
            fs::remove_file(output.join(file)).unwrap();
        }
    }
    fs::remove_dir_all(output).unwrap();
}

#[test]
fn github_images_pass_only_for_their_scene() {
    use crate::render::{GITHUB_IMAGE_FILE, references, scene_names, updates_references};

    // The other tests are rewriting these files.
    if updates_references() {
        return;
    }

    let output = self_test_dir("other-scene");
    let scenes = scene_names();
    for scene in &scenes {
        let Some((_, github)) = references(scene)
            .into_iter()
            .find(|(file, _)| *file == GITHUB_IMAGE_FILE)
        else {
            continue;
        };
        for other in scenes.iter().filter(|other| *other != scene) {
            let result = compare_references(&references(other), &github, &output);
            assert!(result.is_err(), "{scene} also passes for {other}");
        }
    }
    fs::remove_dir_all(output).unwrap();
}

#[test]
fn a_changed_size_fails() {
    let image = |height: u32| Image {
        width: 2,
        height,
        rgba: vec![9; 8 * height as usize],
    };
    let output = self_test_dir("changed-size");
    assert!(compare_images(&image(2), &image(3), &output).is_err());
    fs::remove_dir_all(output).unwrap();
}

#[test]
fn a_changed_tree_names_the_line() {
    let error = compare_trees("a\nb\n", "a\nc\n").unwrap_err();
    assert!(error.contains("line 2: expected `b`, got `c`"), "{error}");
}
