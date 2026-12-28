//! The editor's numbers from `tokens.txt` (data, not drawing code): what CodeMirror takes from the page's CSS.

/// A number from tokens.txt by its name; panics if tokens.txt lacks it (a test reads every name).
pub fn token(name: &str) -> f32 {
    include_str!("tokens.txt")
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .find(|(k, _)| k.trim() == name)
        .and_then(|(_, v)| v.trim().parse().ok())
        .unwrap_or_else(|| panic!("tokens.txt has no number {name}"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_token_reads() {
        for n in ["inherited-font-size", "default-line-height"] { assert!(super::token(n) > 0.0); }
    }
}
