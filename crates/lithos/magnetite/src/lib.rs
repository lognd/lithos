//! `magnetite` (layer L5): manifest grammar `lithos.toml`, package resolution by path and hash; a read-only resolver for products (IP-5, IP-11).
//!
//! Specified by lithos 14.1 (interface contract IC-MAGNETITE, task T18); its edges are the rows of lithos 14.2.2. Toolchain 0.1.
//! Frozen for slice 3 (decisions N14-L419, N14-L428): the two readers, [`read_manifest`] and
//! [`read_package`] (WP-MAG, ticket ~F9EQPAN), and the records they return. `resolve`, `lock_entries`,
//! `verify_lock` and `package_row` land with T18. Opens no file: the caller passes bytes, and
//! `path` is the workspace-relative label with `/` separators every span of the readers carries.

use regolith_diag::{Diagnostic, Span};

mod read;

/// The root `lithos.toml` (lithos 10.2, Manifest schema), the keys slice 3 reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    /// `edition`.
    pub edition: String,
    /// `[workspace] members`, in the order written.
    pub members: Vec<String>,
    /// `[workspace] version`: the version of a member that writes no `[package]`.
    pub version: Option<String>,
    /// `[toolchain]`.
    pub toolchain: Toolchain,
    /// `[dependencies]`, in the order written.
    pub dependencies: Vec<Dependency>,
    /// The product tables (`[quartzite]` and the others), in the order written.
    pub products: Vec<ProductTable>,
    /// Keys of the 10.2 grammar parsed and not modelled yet (`stores`, `ledger_store`, `operators`,
    /// `labs`, `cc`, product keys past `version`), dotted, in file order. The caller refuses each
    /// as a tool defect naming it; it is never a user diagnostic.
    pub unread: Vec<(String, Span)>,
}

/// `[toolchain]` (lithos 10.2, Toolchain).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toolchain {
    /// `lithos`, the toolchain version.
    pub lithos: String,
    /// `build`: `(<platform>, sha256:<hash>)`, in the order written.
    pub build: Vec<(String, String)>,
}

/// One `[dependencies]` entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependency {
    /// The package name.
    pub name: String,
    /// The version.
    pub version: String,
    /// `path`, relative to the root, for a path package; `None` for a std package.
    pub path: Option<String>,
    /// The entry.
    pub span: Span,
}

/// One product table (`[quartzite]`, `[galena]`, `[cuprite]`, `[hematite]`, `[fluorite]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductTable {
    /// The product name.
    pub product: String,
    /// `version`, the product tier, and its value's span; `None`: the tier the toolchain carries.
    pub version: Option<(String, Span)>,
    /// The table header.
    pub span: Span,
}

/// A member or package `lithos.toml`: its `[package]` table (lithos 10.2, Package manifest).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    /// `name`.
    pub name: String,
    /// `version`.
    pub version: String,
    /// `products`, in the order written.
    pub products: Vec<String>,
    /// `files`, glob patterns; empty when absent (every file).
    pub files: Vec<String>,
    /// Keys of the 10.2 grammar parsed and not modelled yet (`requires`), in file order.
    pub unread: Vec<(String, Span)>,
}

/// Reads the root manifest (edition 0.1 grammar).
///
/// `path` is a label, never opened (N14-L419).
///
/// # Errors
/// `M00125 manifest_incomplete` for a missing required key, naming the line to add;
/// `M00104 argument_unresolved` for an unknown key, naming the nearest keys.
// frob:tests crates/lithos/magnetite/tests/freeze.rs::the_slice_3_readers_are_the_frozen_ones
pub fn read_manifest(path: &str, bytes: &[u8]) -> Result<Manifest, Vec<Diagnostic>> {
    read::read_manifest(path, bytes)
}

/// Reads a member or package manifest: the `[package]` table of 10.2 (N14-L419).
///
/// # Errors
/// `M00125 manifest_incomplete` for a missing `name`, `version` or `products`;
/// `M00104 argument_unresolved` for an unknown key.
// frob:tests crates/lithos/magnetite/tests/freeze.rs::the_slice_3_readers_are_the_frozen_ones
pub fn read_package(path: &str, bytes: &[u8]) -> Result<Package, Vec<Diagnostic>> {
    read::read_package(path, bytes)
}

/// The product whose source extension `path` carries (lithos 10.1 file extensions): what a member
/// without a `[package]` table is inferred to hold (10.2 Members, decision N14-L432).
// frob:tests crates/lithos/magnetite/tests/manifest.rs::a_source_extension_names_its_product
#[must_use]
pub fn product_of(path: &str) -> Option<&'static str> {
    let (_, ext) = path.rsplit_once('.')?;
    match ext {
        "qz" => Some("quartzite"),
        "gln" => Some("galena"),
        "cup" => Some("cuprite"),
        "hem" => Some("hematite"),
        "flu" => Some("fluorite"),
        _ => None,
    }
}

/// Whether `name` is a package name of 10.2: dotted lower snake segments.
// frob:tests crates/quartzite/qz/tests/workspace.rs::a_member_that_cannot_be_inferred_is_m00125_at_its_entry
#[must_use]
pub fn is_package_name(name: &str) -> bool {
    read::is_package_name(name)
}

/// The package name of the member `.`, from the root directory's name: lowercased, any other
/// character `_`, and `p_` before a segment that does not start with a letter (10.2 Members,
/// decision N14-L433). The root has no member manifest to say otherwise.
// frob:tests crates/lithos/magnetite/tests/manifest.rs::a_source_extension_names_its_product
#[must_use]
pub fn root_package_name(dir: &str) -> String {
    let segments: Vec<String> = dir
        .split('.')
        .map(|seg| {
            let s: String = seg
                .chars()
                .map(|c| match c.to_ascii_lowercase() {
                    c @ ('a'..='z' | '0'..='9' | '_') => c,
                    _ => '_',
                })
                .collect();
            if s.starts_with(|c: char| c.is_ascii_lowercase()) {
                s
            } else {
                format!("p_{s}")
            }
        })
        .collect();
    segments.join(".")
}
