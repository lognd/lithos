//! IC-STORE behaviour: `get` refusals (`M00106`, `M00118`), path safety, the `gc_plan` pin rule.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use regolith_hash::{Sha256, sha256};
use regolith_store::{BlobRef, Store, StoreError, Uri};

/// A fresh, empty `<tmp>/<name>/.lithos/store`.
fn fresh(name: &str) -> PathBuf {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    match fs::remove_dir_all(&base) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => panic!("clear {}: {e}", base.display()),
    }
    let root = base.join(".lithos").join("store");
    fs::create_dir_all(&root).unwrap();
    root
}

fn put(store: &Store, bytes: &[u8]) -> BlobRef {
    let h = sha256(bytes);
    fs::write(store.path_of(&h), bytes).unwrap();
    blob_ref(h, bytes.len() as u64)
}

fn blob_ref(sha256: Sha256, bytes: u64) -> BlobRef {
    BlobRef {
        sha256,
        bytes,
        uri: None,
    }
}

#[test]
fn path_of_is_the_hex_hash_directly_under_the_root() {
    let store = Store::new(fresh("path_of"), None);
    let h = sha256(b"abc");
    let p = store.path_of(&h);
    assert_eq!(p.parent(), Some(store.root()));
    assert_eq!(p.file_name().unwrap().to_str(), Some(h.to_hex().as_str()));
}

#[test]
fn get_returns_the_cited_bytes() {
    let store = Store::new(fresh("get_ok"), None);
    let r = put(&store, b"trace data");
    assert_eq!(store.get(&r).unwrap(), b"trace data");
    let empty = put(&store, b"");
    assert_eq!(store.get(&empty).unwrap(), b"");
}

#[test]
fn missing_blob_is_m00106() {
    let store = Store::new(fresh("missing"), None);
    let e = store
        .get(&blob_ref(sha256(b"never written"), 13))
        .unwrap_err();
    assert!(matches!(e, StoreError::Missing { .. }), "{e:?}");
    assert_eq!(e.code().to_string(), "M00106");
    assert_eq!(e.to_diag().code().to_string(), "M00106");
}

#[test]
fn absent_store_directory_is_m00106() {
    let store = Store::new(fresh("no_root").join("nowhere"), None);
    let e = store.get(&blob_ref(sha256(b"x"), 1)).unwrap_err();
    assert_eq!(e.code().to_string(), "M00106");
}

#[test]
fn corrupt_blob_is_refused_with_m00118() {
    let store = Store::new(fresh("corrupt"), None);
    let r = put(&store, b"original bytes");
    // Same length, one byte flipped; then truncated; then extended.
    for bad in [
        &b"original byteZ"[..],
        b"original",
        b"original bytes and more",
    ] {
        fs::write(store.path_of(&r.sha256), bad).unwrap();
        let e = store.get(&r).unwrap_err();
        assert!(
            matches!(&e, StoreError::HashMismatch { cited, found, .. }
                if *cited == r.sha256 && *found == sha256(bad)),
            "{e:?}"
        );
        assert_eq!(e.code().to_string(), "M00118");
        assert_eq!(e.to_diag().code().to_string(), "M00118");
    }
}

#[test]
fn a_wrong_byte_count_in_the_ref_is_refused_with_m00118() {
    let store = Store::new(fresh("size"), None);
    let mut r = put(&store, b"four");
    r.bytes = 5;
    let e = store.get(&r).unwrap_err();
    assert!(
        matches!(
            e,
            StoreError::SizeMismatch {
                cited: 5,
                found: 4,
                ..
            }
        ),
        "{e:?}"
    );
    assert_eq!(e.code().to_string(), "M00118");
}

/// Traversal: the only path `get` opens is `root/<64 hex>`; a `uri` pointing at bytes that do
/// hash to the citing hash, outside the store, is never followed.
#[test]
fn uri_is_never_read() {
    let root = fresh("traversal");
    let secret = root.parent().unwrap().parent().unwrap().join("secret");
    fs::write(&secret, b"outside").unwrap();
    let store = Store::new(&root, Some(Uri::new("file:///../..")));
    for uri in ["../../secret", secret.to_str().unwrap()] {
        let r = BlobRef {
            sha256: sha256(b"outside"),
            bytes: 7,
            uri: Some(Uri::new(uri)),
        };
        assert_eq!(store.get(&r).unwrap_err().code().to_string(), "M00106");
    }
}

#[test]
fn a_directory_in_a_blob_slot_is_refused() {
    let store = Store::new(fresh("dir_slot"), None);
    let h = sha256(b"x");
    fs::create_dir(store.path_of(&h)).unwrap();
    let e = store.get(&blob_ref(h, 1)).unwrap_err();
    assert_eq!(e.code().to_string(), "M00106");
}

/// A link in a blob slot is refused even when its target has the cited bytes. Creating a link
/// needs a privilege on Windows; without it the test has nothing to check.
#[test]
fn a_symlink_out_of_the_store_is_refused() {
    let root = fresh("symlink");
    let outside = root.parent().unwrap().join("outside");
    fs::write(&outside, b"outside").unwrap();
    let store = Store::new(&root, None);
    let h = sha256(b"outside");
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(&outside, store.path_of(&h));
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(&outside, store.path_of(&h));
    if made.is_err() {
        eprintln!("symlink not permitted here; not checked");
        return;
    }
    let e = store.get(&blob_ref(h, 7)).unwrap_err();
    assert_eq!(e.code().to_string(), "M00106");
    assert!(store.gc_plan(&HashSet::new()).blobs().is_empty());
}

#[test]
fn gc_plan_lists_only_blob_named_files() {
    let store = Store::new(fresh("gc_names"), None);
    let r = put(&store, b"a");
    let hex = sha256(b"b").to_hex();
    for name in [
        "README".to_owned(),
        hex.to_uppercase(),
        format!("{hex}.tmp"),
        hex[..63].to_owned(),
    ] {
        fs::write(store.root().join(name), b"b").unwrap();
    }
    fs::create_dir(store.path_of(&sha256(b"c"))).unwrap();
    let plan = store.gc_plan(&HashSet::new());
    assert_eq!(plan.blobs().len(), 1);
    assert_eq!(plan.blobs()[0].sha256, r.sha256);
    assert_eq!(plan.blobs()[0].bytes, 1);
    assert_eq!(plan.blobs()[0].path, store.path_of(&r.sha256));
}

#[test]
fn gc_plan_of_an_absent_store_is_empty() {
    let store = Store::new(fresh("gc_absent").join("nowhere"), None);
    assert!(store.gc_plan(&HashSet::new()).blobs().is_empty());
}

/// Property (14.3 T06): for any pinned set, the plan is exactly the unpinned blobs, in hash
/// order, and never a member of `pinned`.
#[test]
fn gc_plan_never_lists_a_pinned_blob() {
    let store = Store::new(fresh("gc_pin"), None);
    let all: Vec<Sha256> = (0u8..24).map(|i| put(&store, &[i]).sha256).collect();
    // xorshift64: fixed seed, no dependency.
    let mut x = 0x9e37_79b9_7f4a_7c15u64;
    for _ in 0..200 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let mut pinned: HashSet<Sha256> = (0..all.len())
            .filter(|i| x >> i & 1 == 1)
            .map(|i| all[i])
            .collect();
        pinned.insert(sha256(b"pinned but not stored"));
        let listed: Vec<Sha256> = store
            .gc_plan(&pinned)
            .blobs()
            .iter()
            .map(|b| b.sha256)
            .collect();
        assert!(listed.iter().all(|h| !pinned.contains(h)));
        let mut want: Vec<Sha256> = all
            .iter()
            .filter(|h| !pinned.contains(h))
            .copied()
            .collect();
        want.sort();
        assert_eq!(listed, want);
    }
}

#[test]
fn the_remote_is_carried_verbatim() {
    let store: Store = Store::new(fresh("remote"), Some(Uri::new("s3://bucket/p")));
    let remote: &Uri = Store::remote(&store).unwrap();
    assert_eq!(Uri::as_str(remote), "s3://bucket/p");
    assert!(Store::remote(&Store::new(store.root(), None)).is_none());
}

#[test]
fn errors_carry_their_code_and_witness() {
    let e: StoreError = StoreError::HashMismatch {
        cited: sha256(b"a"),
        found: sha256(b"b"),
        uri: None,
    };
    assert_eq!(StoreError::code(&e).to_string(), "M00118");
    let d = StoreError::to_diag(&e);
    assert_eq!(d.code(), StoreError::code(&e));
    assert!(e.to_string().starts_with("M00118 store_hash_mismatch"));
}
