//! Color tokens from `design/dwight-ui-design.md`, sections 2 and 5.1. Every color in the app
//! comes from here; the tests below compare the values with the design tables.

use rune::{Color, Cx};

/// An sRGB color as the design writes it. Rune's `Color` is linear, so it cannot hold these exactly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Srgba {
    rgb: [f32; 3],
    alpha: f32,
}

impl Srgba {
    const fn hex(rgb: u32) -> Self {
        let [_, r, g, b] = rgb.to_be_bytes();
        Self::rgba(r, g, b, 1.0)
    }

    const fn rgba(r: u8, g: u8, b: u8, alpha: f32) -> Self {
        Self {
            rgb: [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0],
            alpha,
        }
    }

    /// This color painted over an opaque one. Use it for every translucent token: Rune blends in
    /// linear light by default, which would draw them brighter than the design.
    pub fn over(self, background: Self) -> Self {
        debug_assert!(background.alpha == 1.0, "the background must be opaque");
        let mix = |i: usize| self.rgb[i] * self.alpha + background.rgb[i] * (1.0 - self.alpha);
        Self {
            rgb: [mix(0), mix(1), mix(2)],
            alpha: 1.0,
        }
    }
}

impl From<Srgba> for Color {
    fn from(color: Srgba) -> Self {
        let [r, g, b] = color.rgb.map(rune::color::srgb_decode);
        Self {
            r,
            g,
            b,
            a: color.alpha,
        }
    }
}

/// A drop shadow with a CSS blur radius, as Rune's `El::shadow` takes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub y: f32,
    pub blur: f32,
    pub color: Srgba,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub background: Srgba,
    pub surface: Srgba,
    pub surface_open: Srgba,
    pub well: Srgba,
    pub bar: Srgba,
    pub segment: Srgba,
    pub raised: Srgba,
    pub selection: Srgba,
    pub hover: Srgba,
    pub hairline: Srgba,
    pub button: Srgba,
    pub window_rim: Srgba,
    pub highlight_hi: Srgba,
    pub text: Srgba,
    pub text_dim: Srgba,
    pub faint: Srgba,
    pub gold: Srgba,
    pub gold_text: Srgba,
    pub focus: Srgba,
    pub gold_line: Srgba,
    pub beet: Srgba,
    pub danger: Srgba,
    pub danger_tint: Srgba,
    pub shadow_win: [Shadow; 2],
    /// Width of the leading selection rail.
    pub rail: f32,
    /// Width of the focus ring. The search underline stays 2 points in every theme.
    pub focus_ring: f32,
}

const fn shadow_win(r: u8, g: u8, b: u8, wide: f32, tight: f32) -> [Shadow; 2] {
    [
        Shadow {
            y: 8.0,
            blur: 22.0,
            color: Srgba::rgba(r, g, b, wide),
        },
        Shadow {
            y: 2.0,
            blur: 5.0,
            color: Srgba::rgba(r, g, b, tight),
        },
    ]
}

pub const OBSIDIAN: Theme = Theme {
    background: Srgba::hex(0x100F10),
    surface: Srgba::hex(0x1D1B1B),
    surface_open: Srgba::hex(0x272323),
    well: Srgba::hex(0x151313),
    bar: Srgba::hex(0x171515),
    segment: Srgba::hex(0x2C2826),
    raised: Srgba::hex(0x262321),
    selection: Srgba::hex(0x3B3531),
    hover: Srgba::rgba(239, 232, 223, 0.032),
    hairline: Srgba::rgba(239, 232, 223, 0.065),
    button: Srgba::rgba(239, 232, 223, 0.070),
    window_rim: Srgba::rgba(239, 232, 223, 0.085),
    highlight_hi: Srgba::rgba(255, 250, 245, 0.140),
    text: Srgba::hex(0xEFE8DF),
    text_dim: Srgba::hex(0xA9A097),
    faint: Srgba::hex(0x6E6660),
    gold: Srgba::hex(0xE7AA32),
    gold_text: Srgba::hex(0xF3AF32),
    focus: Srgba::hex(0xE3C489),
    gold_line: Srgba::rgba(231, 170, 50, 0.085),
    beet: Srgba::hex(0xB5533E),
    danger: Srgba::hex(0xEC857D),
    danger_tint: Srgba::rgba(236, 133, 125, 0.12),
    shadow_win: shadow_win(0, 0, 0, 0.30, 0.22),
    rail: 3.0,
    focus_ring: 2.0,
};

pub const PAPER: Theme = Theme {
    background: Srgba::hex(0xF1ECE5),
    surface: Srgba::hex(0xFFFEFA),
    surface_open: Srgba::hex(0xFAF6EF),
    well: Srgba::hex(0xEDE7DE),
    bar: Srgba::hex(0xEAE3D9),
    segment: Srgba::hex(0xFDFBF7),
    raised: Srgba::hex(0xEAE3D9),
    selection: Srgba::hex(0xDED3C3),
    hover: Srgba::rgba(35, 31, 29, 0.030),
    hairline: Srgba::rgba(35, 31, 29, 0.075),
    button: Srgba::rgba(35, 31, 29, 0.065),
    window_rim: Srgba::rgba(35, 31, 29, 0.100),
    highlight_hi: Srgba::rgba(255, 255, 255, 0.850),
    text: Srgba::hex(0x231F1D),
    text_dim: Srgba::hex(0x5C534D),
    faint: Srgba::hex(0xABA198),
    gold: Srgba::hex(0x996200),
    gold_text: Srgba::hex(0x824900),
    focus: Srgba::hex(0x835200),
    gold_line: Srgba::rgba(153, 98, 0, 0.09),
    beet: Srgba::hex(0x9C3B28),
    danger: Srgba::hex(0xA8261E),
    danger_tint: Srgba::rgba(168, 38, 30, 0.09),
    shadow_win: shadow_win(45, 35, 28, 0.11, 0.07),
    rail: 3.0,
    focus_ring: 2.0,
};

pub const HIGH_CONTRAST_DARK: Theme = Theme {
    background: Srgba::hex(0x000000),
    surface: Srgba::hex(0x000000),
    surface_open: Srgba::hex(0x0D0C0C),
    well: Srgba::hex(0x000000),
    bar: Srgba::hex(0x000000),
    raised: Srgba::hex(0x1C1918),
    selection: Srgba::hex(0x3A3431),
    segment: Srgba::hex(0x3A3431),
    hairline: Srgba::hex(0xDDD5CC),
    window_rim: Srgba::hex(0xDDD5CC),
    text: Srgba::hex(0xFFFFFF),
    text_dim: Srgba::hex(0xDDD5CC),
    gold: Srgba::hex(0xF0C876),
    gold_text: Srgba::hex(0xF5D594),
    focus: Srgba::hex(0xFFE0A0),
    danger: Srgba::hex(0xFFB0A9),
    rail: 4.0,
    focus_ring: 3.0,
    ..OBSIDIAN
};

pub const HIGH_CONTRAST_LIGHT: Theme = Theme {
    background: Srgba::hex(0xFFFFFF),
    surface: Srgba::hex(0xFFFFFF),
    surface_open: Srgba::hex(0xFFFFFF),
    well: Srgba::hex(0xF6F2EC),
    bar: Srgba::hex(0xF6F2EC),
    raised: Srgba::hex(0xEFE8DE),
    selection: Srgba::hex(0xD5C8B5),
    segment: Srgba::hex(0xD5C8B5),
    hairline: Srgba::hex(0x38312D),
    window_rim: Srgba::hex(0x38312D),
    text: Srgba::hex(0x000000),
    text_dim: Srgba::hex(0x38312D),
    gold: Srgba::hex(0x6A4708),
    gold_text: Srgba::hex(0x5A3C05),
    focus: Srgba::hex(0x4A3000),
    danger: Srgba::hex(0x8A1610),
    rail: 4.0,
    focus_ring: 3.0,
    ..PAPER
};

impl Theme {
    /// The theme for the system's current appearance. Rune rebuilds the view when that changes.
    pub fn of_system<S>(cx: &Cx<S>) -> &'static Self {
        match (cx.system_dark(), cx.system_increased_contrast()) {
            (true, false) => &OBSIDIAN,
            (false, false) => &PAPER,
            (true, true) => &HIGH_CONTRAST_DARK,
            (false, true) => &HIGH_CONTRAST_LIGHT,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    const DESIGN: &str = include_str!("../../../design/dwight-ui-design.md");

    fn tokens(theme: &Theme) -> BTreeMap<&'static str, Srgba> {
        // Without `..`, so a new token cannot be left out of these tests.
        let Theme {
            background,
            surface,
            surface_open,
            well,
            bar,
            segment,
            raised,
            selection,
            hover,
            hairline,
            button,
            window_rim,
            highlight_hi,
            text,
            text_dim,
            faint,
            gold,
            gold_text,
            focus,
            gold_line,
            beet,
            danger,
            danger_tint,
            shadow_win: _,
            rail: _,
            focus_ring: _,
        } = *theme;
        BTreeMap::from([
            ("background", background),
            ("surface", surface),
            ("surface_open", surface_open),
            ("well", well),
            ("bar", bar),
            ("segment", segment),
            ("raised", raised),
            ("selection", selection),
            ("hover", hover),
            ("hairline", hairline),
            ("button", button),
            ("window_rim", window_rim),
            ("highlight_hi", highlight_hi),
            ("text", text),
            ("text_dim", text_dim),
            ("faint", faint),
            ("gold", gold),
            ("gold_text", gold_text),
            ("focus", focus),
            ("gold_line", gold_line),
            ("beet", beet),
            ("danger", danger),
            ("danger_tint", danger_tint),
        ])
    }

    /// `(names, cells)` for each row under `heading` whose first cell holds tokens in backticks.
    fn design_rows(heading: &str) -> Vec<(Vec<&'static str>, Vec<&'static str>)> {
        let section = DESIGN.split_once(heading).unwrap().1;
        let section = section.split("\n#").next().unwrap();
        section
            .lines()
            .filter(|line| line.starts_with("| `"))
            .map(|line| {
                let cells: Vec<_> = line.trim_matches('|').split('|').map(str::trim).collect();
                (names(cells[0]), cells[1..].to_vec())
            })
            .collect()
    }

    fn parse(cell: &str) -> Srgba {
        let value = cell.trim_matches('`');
        if let Some(hex) = value.strip_prefix('#') {
            assert_eq!(hex.len(), 6, "{cell}");
            return Srgba::hex(u32::from_str_radix(hex, 16).unwrap());
        }
        let channels = value
            .strip_prefix("rgba(")
            .unwrap()
            .strip_suffix(')')
            .unwrap();
        let channels: Vec<_> = channels.split(',').collect();
        assert_eq!(channels.len(), 4, "{cell}");
        let byte = |i: usize| channels[i].parse().unwrap();
        Srgba::rgba(byte(0), byte(1), byte(2), channels[3].parse().unwrap())
    }

    #[test]
    fn tokens_match_the_design_tables() {
        let mut dark = BTreeMap::new();
        let mut light = BTreeMap::new();
        for heading in ["### 2.1", "### 2.2"] {
            for (names, cells) in design_rows(heading) {
                for name in names {
                    dark.insert(name, parse(cells[1]));
                    light.insert(name, parse(cells[2]));
                }
            }
        }
        assert_eq!(tokens(&OBSIDIAN), dark);
        assert_eq!(tokens(&PAPER), light);

        for (names, cells) in design_rows("### 2.6") {
            // The keycap row names a part of a look, not a token.
            for name in names.into_iter().filter(|name| !name.starts_with('.')) {
                dark.insert(name, parse(cells[0]));
                light.insert(name, parse(cells[1]));
            }
        }
        for theme in [&mut dark, &mut light] {
            let stroke = theme["text_dim"];
            theme.insert("hairline", stroke);
            theme.insert("window_rim", stroke);
        }
        assert_eq!(tokens(&HIGH_CONTRAST_DARK), dark);
        assert_eq!(tokens(&HIGH_CONTRAST_LIGHT), light);
    }

    fn contrast(a: Srgba, b: Srgba) -> f64 {
        let luminance = |color: Srgba| {
            assert!(color.alpha == 1.0, "composite translucent colors first");
            let [r, g, b] = color.rgb.map(|channel| {
                let channel = f64::from(channel);
                if channel <= 0.04045 {
                    channel / 12.92
                } else {
                    ((channel + 0.055) / 1.055).powf(2.4)
                }
            });
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// The names in backticks, such as `well` and `bar`.
    fn names(cell: &'static str) -> Vec<&'static str> {
        cell.split('`').skip(1).step_by(2).collect()
    }

    /// Takes the pairs and thresholds from design section 2.5, so none can be left out here.
    /// Syntax colors and keycap legends have no tokens yet.
    #[test]
    fn wcag_aa_contrast() {
        let section = DESIGN.split_once("### 2.5").unwrap().1;
        let rows: Vec<Vec<&str>> = section
            .lines()
            .skip_while(|line| !line.starts_with("| :---"))
            .skip(1)
            .take_while(|line| line.starts_with('|'))
            .map(|line| line.trim_matches('|').split('|').map(str::trim).collect())
            .collect();
        for (theme_name, theme) in [
            ("Obsidian", &OBSIDIAN),
            ("Paper", &PAPER),
            ("High-Contrast Dark", &HIGH_CONTRAST_DARK),
            ("High-Contrast Light", &HIGH_CONTRAST_LIGHT),
        ] {
            let tokens = tokens(theme);
            let surfaces: Vec<_> = design_rows("### 2.1")
                .into_iter()
                .flat_map(|(names, _)| names)
                .filter(|name| {
                    tokens[name].alpha == 1.0 && !["hairline", "window_rim"].contains(name)
                })
                .collect();
            assert_eq!(surfaces.len(), 8);

            let mut checked = BTreeMap::new();
            for row in &rows {
                let required: f64 = names(row[2])[0]
                    .strip_suffix(":1")
                    .unwrap()
                    .parse()
                    .unwrap();
                let backgrounds: Vec<Vec<&str>> = if row[1] == "All §2.1 opaque surfaces" {
                    surfaces.iter().map(|name| vec![*name]).collect()
                } else {
                    row[1].split(',').map(names).collect()
                };
                for foreground in names(row[0]) {
                    for background in &backgrounds {
                        let color = match background[..] {
                            [name] => tokens[name],
                            [tint, below] => tokens[tint].over(tokens[below]),
                            _ => panic!("cannot read {:?}", row[1]),
                        };
                        let ratio = contrast(tokens[foreground], color);
                        assert!(
                            ratio >= required,
                            "{theme_name}: {foreground} on {background:?} is {ratio}, below {required}"
                        );
                        *checked.entry(foreground).or_insert(0) += 1;
                    }
                }
            }
            let expected = [
                ("danger", 6),
                ("focus", 8),
                ("gold", 5),
                ("gold_text", 3),
                ("text", 8),
                // All surfaces, then the code preview's two backgrounds.
                ("text_dim", 10),
            ];
            assert_eq!(checked, BTreeMap::from(expected), "{theme_name}");
        }
    }

    #[test]
    fn shadows_and_strokes_match_the_design() {
        let parse_shadow = |text: &'static str| {
            let (offsets, color) = text.split_once(" rgba").unwrap();
            let [_, y, blur] = offsets.split(' ').collect::<Vec<_>>()[..] else {
                panic!("cannot read {text}");
            };
            let points = |value: &str| value.trim_end_matches("px").parse().unwrap();
            let (color, _) = color.split_once(')').unwrap();
            Shadow {
                y: points(y),
                blur: points(blur),
                color: parse(format!("rgba{color})").leak()),
            }
        };
        let text = DESIGN
            .split_once("elevation shadow `shadow_win`")
            .unwrap()
            .1;
        for (shadows, theme) in names(text).into_iter().zip([&OBSIDIAN, &PAPER]) {
            let (wide, tight) = shadows.split_once("), ").unwrap();
            let wide = format!("{wide})").leak();
            assert_eq!(theme.shadow_win, [parse_shadow(wide), parse_shadow(tight)]);
        }
        for (theme, widths) in [
            (&OBSIDIAN, (3.0, 2.0)),
            (&PAPER, (3.0, 2.0)),
            (&HIGH_CONTRAST_DARK, (4.0, 3.0)),
            (&HIGH_CONTRAST_LIGHT, (4.0, 3.0)),
        ] {
            assert_eq!((theme.rail, theme.focus_ring), widths);
        }
    }

    #[test]
    fn contrast_matches_known_ratios() {
        let (black, white) = (Srgba::hex(0x000000), Srgba::hex(0xFFFFFF));
        assert!((contrast(black, white) - 21.0).abs() < 1e-9);
        // The closest gray below AA on white, which rounding to 4.5 would let through.
        let ratio = contrast(Srgba::hex(0x777777), white);
        assert!((4.47..4.49).contains(&ratio), "{ratio}");
        let half = Srgba::rgba(255, 255, 255, 0.5).over(black);
        assert_eq!(half.rgb, [0.5; 3]);
    }
}
