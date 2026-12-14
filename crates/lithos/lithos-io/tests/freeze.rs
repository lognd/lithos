//! Freeze test of IC-IO, the slice 3 part (decision N14-L428): `Writer::new` and
//! `Writer::write_artifact` bound to their frozen types (`new` and `root` are called, they read nothing); `write_artifact` is not called, since its
//! body is `todo!()`.

use std::path::Path;

use lithos_io::{BlobRef, IoError, Writer};

#[test]
fn the_slice_3_writer_is_the_frozen_one() {
    let _: fn(&Path) -> Writer = Writer::new;
    let _: fn(&Writer, &Path, &[u8]) -> Result<BlobRef, IoError> = Writer::write_artifact;
    let root = Path::new("ws");
    assert_eq!(Writer::new(root).root(), root);
}
