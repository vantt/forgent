//! Which form the store of a clone is in, as the record beside it says. Here so that a program that must not open a
//! store, the installer above all, can still tell whether an older release could read it.
use crate::error::{invalid, Error};

/// Where the record is, below the git common directory.
pub const RECORD_PATH: &str = "fgos/events/store.json";

/// The version of a store whose events are in the database. Version 1 is the form of files the older releases write.
pub const DATABASE_FORM: u32 = 2;

/// The version a record names.
pub fn form_of(record: &[u8]) -> Result<u32, Error> {
    serde_json::from_slice::<serde_json::Value>(record)
        .ok()
        .and_then(|value| value.get("v")?.as_u64())
        .and_then(|v| u32::try_from(v).ok())
        .filter(|v| (1..=DATABASE_FORM).contains(v))
        .ok_or_else(|| invalid("malformed store record"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_names_a_known_form_or_is_refused() {
        assert_eq!(form_of(br#"{"v":1}"#).unwrap(), 1);
        assert_eq!(form_of(br#"{"v":2,"storeId":"x"}"#).unwrap(), DATABASE_FORM);
        for bad in [&br#"{"v":3}"#[..], br#"{"v":0}"#, b"{}", b"not json"] {
            assert!(form_of(bad).is_err());
        }
    }
}
