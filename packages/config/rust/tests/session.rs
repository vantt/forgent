//! The session class: the OS fact only raises the class, the marker decides otherwise.

use fgos_config::session::{class_from, CONFINED_MARKER};
use fgos_config::snapshot::SessionClass;

fn marker(value: Option<&str>) -> impl Fn(&str) -> Option<String> + '_ {
    move |name| {
        assert_eq!(name, CONFINED_MARKER, "only the marker is looked up");
        value.map(str::to_string)
    }
}

#[test]
fn the_os_fact_raises_the_class_over_an_unset_marker() {
    assert_eq!(
        class_from(Some(true), marker(None)),
        SessionClass::Confined,
        "a worker that unset the marker is still confined"
    );
    assert_eq!(
        class_from(Some(true), |_| panic!(
            "the marker is not read when the OS says the gate is pid 1"
        )),
        SessionClass::Confined
    );
}

#[test]
fn without_an_os_raise_marker_one_is_confined_and_everything_else_is_unconfined() {
    assert_eq!(class_from(None, marker(Some("1"))), SessionClass::Confined);
    for other in [None, Some("0"), Some(""), Some("true"), Some(" 1")] {
        assert_eq!(
            class_from(None, marker(other)),
            SessionClass::Unconfined,
            "{other:?}"
        );
    }
}
