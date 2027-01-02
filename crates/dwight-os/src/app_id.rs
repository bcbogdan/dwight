use std::fmt::Write;

use dwight_sdk::apps::AppId;
use sha2::{Digest, Sha256};
use unicode_normalization::UnicodeNormalization;

/// Ranking history stores the result, so the same installation must give the same ID forever. The
/// rules are in `docs/plugin-app-launcher.md#app-id`.
///
/// `install_path` starts with a root as spelled there, such as `~/Applications`, never with the
/// user's real home folder.
pub fn derive(bundle_id: &str, install_path: &str) -> AppId {
    let path: String = install_path.nfc().collect();
    let mut hash = Sha256::new();
    for text in [bundle_id, &path] {
        let len = u32::try_from(text.len()).expect("bundle IDs and paths are far below 4 GiB");
        hash.update(len.to_be_bytes());
        hash.update(text);
    }
    let mut id = String::from("mac-");
    for byte in &hash.finalize()[..16] {
        write!(id, "{byte:02x}").expect("writing to a string cannot fail");
    }
    id.parse().expect("hex digits are valid in an item ID")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_match_the_committed_vectors() {
        let vectors: Vec<_> = include_str!("app_id_vectors.tsv")
            .lines()
            .filter(|line| !line.starts_with('#'))
            .map(|line| line.split('\t').collect::<Vec<_>>())
            .collect();
        assert_eq!(vectors.len(), 8);
        for vector in vectors {
            let [id, bundle_id, path] = vector[..] else {
                panic!("expected three columns: {vector:?}");
            };
            let path = path
                .replace("\\u{e9}", "\u{e9}")
                .replace("\\u{301}", "\u{301}");
            assert_eq!(derive(bundle_id, &path).as_str(), id, "{path}");
        }
    }

    #[test]
    fn text_cannot_move_between_the_two_inputs() {
        assert_ne!(derive("ab", "c"), derive("a", "bc"));
    }
}
