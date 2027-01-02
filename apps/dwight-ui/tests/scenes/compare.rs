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
