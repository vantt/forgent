//! The session class: whether the caller runs inside a confined dispatch.
//!
//! Where the operating system can say so (Linux), the class comes from `fgos_identity::confined_by_os`: the
//! machine's own PID namespace is unconfined, and a namespace whose pid 1 is the fgOS gate is confined, a fact a
//! worker cannot unset. The lookup is not read there.
//!
//! Named fallback, only where no OS fact exists (non-Linux, a non-initial namespace that is not an fgOS launch such
//! as a container, or the kernel refused the read): the confined launch
//! driver sets [`CONFINED_MARKER`] to `1` in every confined worker and this function reads it through a
//! caller-supplied lookup (the crate reads no environment). A worker can unset that marker; there it is
//! information for the session, not a boundary. The sandbox mount is the real boundary either way (Confinement
//! Authority section 9.3 hides the machine-private directory from every confined worker).

use crate::snapshot::SessionClass;

/// The environment variable a confined launch sets; the launch driver's one `--setenv` names the
/// same string (a Node test pins both). Read only as the fallback where the OS gives no fact.
pub const CONFINED_MARKER: &str = "FGOS_CONFINED";

/// The session class from the OS fact when there is one, else from the marker through `lookup`.
pub fn session_class(lookup: impl Fn(&str) -> Option<String>) -> SessionClass {
    class_from(fgos_identity::confined_by_os(), lookup)
}

/// `os` decides when it is `Some`; otherwise the marker is `Confined` when present and equal to `1`.
pub fn class_from(os: Option<bool>, lookup: impl Fn(&str) -> Option<String>) -> SessionClass {
    match os {
        Some(true) => SessionClass::Confined,
        Some(false) => SessionClass::Unconfined,
        None => match lookup(CONFINED_MARKER).as_deref() {
            Some("1") => SessionClass::Confined,
            _ => SessionClass::Unconfined,
        },
    }
}
