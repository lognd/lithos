//! Shared test support (ticket LC2): a scratch directory in the temp dir, empty on return.

use std::path::PathBuf;

/// An empty directory `<temp>/<name>_<pid>`; a stale one from an earlier run is removed first and
/// any failure other than "not there" fails the test.
pub fn fresh_dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("{name}_{}", std::process::id()));
    if let Err(e) = std::fs::remove_dir_all(&d) {
        assert_eq!(
            e.kind(),
            std::io::ErrorKind::NotFound,
            "cannot clear {}: {e}",
            d.display()
        );
    }
    std::fs::create_dir_all(&d).expect("temp dir");
    d
}
