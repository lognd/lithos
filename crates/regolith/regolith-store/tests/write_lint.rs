//! Rule R-c (14.2): this crate opens no file for writing. `tools/write_lint.py` does not exist
//! yet (T40), so the crate checks its own `src/`.

use std::fs;
use std::path::Path;

#[test]
fn src_has_no_write_call() {
    let banned = [
        "fs::write",
        "File::create",
        "OpenOptions",
        "fs::rename",
        "fs::remove",
        "fs::create_dir",
        "fs::copy",
    ];
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for entry in fs::read_dir(src).unwrap() {
        let path = entry.unwrap().path();
        let text = fs::read_to_string(&path).unwrap();
        for word in banned {
            assert!(!text.contains(word), "{}: {word}", path.display());
        }
    }
}
