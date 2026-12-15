//! The release store names its entries one way, and the purge of `fgctl uninstall` removes only
//! entries of that shape: `is_store_entry_name` is the one rule both read.

use fgos_distribution::store::{is_store_entry_name, StoreEntryKind};

const HEX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

#[test]
fn entry_names_must_have_the_shape_fgos_gave_them() {
    assert!(is_store_entry_name(
        StoreEntryKind::Release,
        &format!("sha256:{HEX}")
    ));
    assert!(is_store_entry_name(
        StoreEntryKind::Release,
        &format!("sha256-{HEX}")
    ));
    assert!(!is_store_entry_name(StoreEntryKind::Release, "sha256:abc"));
    assert!(!is_store_entry_name(
        StoreEntryKind::Release,
        &format!("sha256:{HEX}x")
    ));
    assert!(is_store_entry_name(
        StoreEntryKind::Quarantine,
        &format!("sha256-{HEX}-123")
    ));
    assert!(!is_store_entry_name(
        StoreEntryKind::Quarantine,
        &format!("sha256-{HEX}")
    ));
    assert!(is_store_entry_name(
        StoreEntryKind::Install,
        "act_000001a1.json"
    ));
    assert!(!is_store_entry_name(StoreEntryKind::Install, "act_.json"));
    assert!(!is_store_entry_name(StoreEntryKind::Install, "other.json"));
}

#[test]
fn the_names_the_store_writes_are_names_it_owns() {
    let digest = format!("sha256:{HEX}");
    let release = fgos_distribution::store::release_dir_name(&digest);
    let quarantine = fgos_distribution::store::quarantine_dir_name(&digest, 1_700_000_000_000);
    assert!(is_store_entry_name(StoreEntryKind::Release, &release));
    assert!(is_store_entry_name(StoreEntryKind::Quarantine, &quarantine));
}
