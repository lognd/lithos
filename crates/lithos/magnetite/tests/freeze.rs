//! Freeze test of IC-MAGNETITE, the slice 3 part (decisions N14-L419, N14-L428): the two readers
//! bound to their frozen types, and each called once on an input whose refusal the spec fixes.

use magnetite::{Manifest, Package, read_manifest, read_package};
use regolith_diag::Diagnostic;

const READ_MANIFEST: fn(&str, &[u8]) -> Result<Manifest, Vec<Diagnostic>> = read_manifest;
const READ_PACKAGE: fn(&str, &[u8]) -> Result<Package, Vec<Diagnostic>> = read_package;

const PACKAGE: &[u8] =
    b"[package]\nname = \"p\"\nversion = \"0.1.0\"\nproducts = [\"quartzite\"]\n";

fn codes(ds: &[Diagnostic]) -> Vec<String> {
    ds.iter().map(|d| d.code().to_string()).collect()
}

// Behaviour (lithos 10.2): a workspace manifest without `[workspace]` and `[toolchain]` is
// refused `M00125 manifest_incomplete`, never defaulted.
#[test]
fn the_slice_3_manifest_reader_refuses_a_bare_manifest() {
    let ds = READ_MANIFEST("lithos.toml", b"edition = \"0.1\"\n").expect_err("a bare manifest");
    assert_eq!(codes(&ds), ["M00125", "M00125"], "[workspace], [toolchain]");
}

// The committed example reads to its edition.
#[test]
fn the_slice_3_manifest_reader_reads_the_blinky_example() {
    let example = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../examples/blinky/lithos.toml");
    let bytes = std::fs::read(&example).expect("the blinky manifest");
    let m = READ_MANIFEST("lithos.toml", &bytes).expect("the example manifest reads");
    assert_eq!(m.edition, "0.1");
}

// A package manifest without its `[package]` keys is refused `M00125`, never defaulted.
#[test]
fn the_slice_3_package_reader_refuses_an_empty_manifest() {
    let ds = READ_PACKAGE("pkg/lithos.toml", b"").expect_err("an empty package manifest");
    assert!(!ds.is_empty(), "a refusal holds a diagnostic");
    assert!(
        codes(&ds).iter().all(|c| c == "M00125"),
        "want only M00125 manifest_incomplete: {ds:?}"
    );
}

#[test]
fn the_slice_3_package_reader_reads_a_complete_manifest() {
    let p = READ_PACKAGE("pkg/lithos.toml", PACKAGE).expect("a complete package manifest reads");
    assert_eq!((p.name.as_str(), p.version.as_str()), ("p", "0.1.0"));
    assert_eq!(p.products, ["quartzite"]);
}
