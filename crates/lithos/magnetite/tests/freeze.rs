//! Freeze test of IC-MAGNETITE, the slice 3 part (decisions N14-L419, N14-L428): the two readers
//! bound to their frozen types, and each called once on an input whose refusal the spec fixes.

use magnetite::{Manifest, Package, read_manifest, read_package};
use regolith_diag::Diagnostic;

#[test]
fn the_slice_3_readers_are_the_frozen_ones() {
    let _: fn(&str, &[u8]) -> Result<Manifest, Vec<Diagnostic>> = read_manifest;
    let _: fn(&str, &[u8]) -> Result<Package, Vec<Diagnostic>> = read_package;

    // Behaviour (lithos 10.2): a workspace manifest without `[workspace]` and `[toolchain]` is
    // refused `M00125 manifest_incomplete`, the committed example reads to its edition, and a
    // package manifest without its `[package]` keys is refused the same, never defaulted.
    let ds = read_manifest("lithos.toml", b"edition = \"0.1\"\n").expect_err("a bare manifest");
    assert_eq!(ds.len(), 2, "[workspace] and [toolchain]: {ds:?}");
    assert!(
        ds.iter().all(|d| d.code().to_string() == "M00125"),
        "{ds:?}"
    );
    let example = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../examples/blinky/lithos.toml");
    let bytes = std::fs::read(&example).expect("the blinky manifest");
    let m = read_manifest("lithos.toml", &bytes).expect("the example manifest reads");
    assert_eq!(m.edition, "0.1");
    let ds = read_package("pkg/lithos.toml", b"").expect_err("an empty package manifest");
    assert!(!ds.is_empty(), "a refusal holds a diagnostic");
    assert!(
        ds.iter().all(|d| d.code().to_string() == "M00125"),
        "want only M00125 manifest_incomplete: {ds:?}"
    );
    let p = read_package(
        "pkg/lithos.toml",
        b"[package]\nname = \"p\"\nversion = \"0.1.0\"\nproducts = [\"quartzite\"]\n",
    )
    .expect("a complete package manifest reads");
    assert_eq!((p.name.as_str(), p.version.as_str()), ("p", "0.1.0"));
    assert_eq!(p.products, ["quartzite"]);
}
