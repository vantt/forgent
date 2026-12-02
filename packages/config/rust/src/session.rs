//! The session class: whether the caller runs inside a confined dispatch.
//!
//! The OS fact only raises the class: `fgos_identity::confined_by_os` is `Some(true)` when pid 1 of a non-initial
//! PID namespace is the fgOS gate, a fact a worker cannot unset, and the lookup is not read then.
//!
//! Everywhere else the fact is `None` (the initial namespace included, because a confined head with the
//! peer-sessions grant keeps the host PID namespace) and [`CONFINED_MARKER`] set to `1` by the confined launch
//! driver decides, read through a caller-supplied lookup (the crate reads no environment). A process outside the
//! gate can unset that marker; there it is information for the session, not a boundary. The sandbox mount is the
//! real boundary either way (Confinement Authority section 9.3 hides the machine-private directory from every
//! confined worker).

use crate::snapshot::SessionClass;

/// The environment variable a confined launch sets; the launch driver's one `--setenv` names the
/// same string (a Node test pins both). Read whenever the OS does not say the gate is pid 1.
pub const CONFINED_MARKER: &str = "FGOS_CONFINED";

/// The session class from the OS fact when it raises, else from the marker through `lookup`.
pub fn session_class(lookup: impl Fn(&str) -> Option<String>) -> SessionClass {
    class_from(fgos_identity::confined_by_os(), lookup)
}

/// `Some(true)` is `Confined`; otherwise the marker is `Confined` when present and equal to `1`.
pub fn class_from(os: Option<bool>, lookup: impl Fn(&str) -> Option<String>) -> SessionClass {
    if os == Some(true) {
        return SessionClass::Confined;
    }
    match lookup(CONFINED_MARKER).as_deref() {
        Some("1") => SessionClass::Confined,
        _ => SessionClass::Unconfined,
    }
}
