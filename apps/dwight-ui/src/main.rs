//! Dwight's resident desktop app. See `README.md` for scenes, recordings and reference images.

mod app;
mod fonts;
mod frame;
mod glyph;
mod scenes;
mod theme;
mod typography;
mod window;

fn main() {
    fonts::install();
    window::run();
}
