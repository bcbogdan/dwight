//! Bundled fonts. Versions and sources are in `assets/fonts/README.md`.

pub const UI: &str = "Inter Variable";
pub const CODE: &str = "JetBrains Mono";

const FILES: [(&str, &[u8]); 2] = [
    (
        UI,
        include_bytes!("../assets/fonts/inter/InterVariable.ttf"),
    ),
    (
        CODE,
        include_bytes!("../assets/fonts/jetbrains-mono/JetBrainsMono-wght.ttf"),
    ),
];

/// Call before the first window opens.
pub fn install() {
    for (family, bytes) in FILES {
        let registered = rune::text::add_static_font(bytes);
        // Rune would otherwise fall back to another font without a word.
        assert!(
            registered.iter().any(|name| name == family),
            "bundled font {family} registered as {registered:?}"
        );
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn bundled_fonts_have_the_names_styles_ask_for() {
        super::install();
    }
}
