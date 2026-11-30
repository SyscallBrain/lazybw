//! XDG base directories, read the same way on every platform.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// `$var` when it holds an absolute path (the XDG spec ignores relative
/// ones), otherwise `fallback` under the home directory.
pub(super) fn dir(var: &str, home: Option<&Path>, fallback: &str) -> PathBuf {
    choose(std::env::var_os(var), home, fallback)
}

/// Chooses `value` when it is an absolute path, otherwise `fallback` under
/// `home`. A separate function so the test does not have to change the
/// process environment.
fn choose(value: Option<OsString>, home: Option<&Path>, fallback: &str) -> PathBuf {
    value
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home.map_or_else(|| PathBuf::from(fallback), |h| h.join(fallback)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_absolute_values_are_used() {
        let home = Path::new("/home/someone");
        assert_eq!(choose(Some("/srv/conf".into()), Some(home), ".config"), Path::new("/srv/conf"));
        assert_eq!(
            choose(Some("relative/conf".into()), Some(home), ".config"),
            Path::new("/home/someone/.config")
        );
        assert_eq!(
            choose(None, Some(home), ".local/state"),
            Path::new("/home/someone/.local/state")
        );
    }
}
