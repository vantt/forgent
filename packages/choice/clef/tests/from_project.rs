//! Behaviour: the adapter finds its two values only through the secrets seam, for consumer `clef`. It sets the
//! process environment (HOME and the two names), so it keeps its own process.
use fgos_choice_clef::{missing_report, Clef, Settings, ACCOUNT_SECRET, TOKEN_SECRET};

#[test]
fn both_values_found_gives_an_adapter_and_either_missing_gives_none_with_a_report_that_names_no_value(
) {
    let home = fgos_process::test_support::temp_dir()
        .join(format!("fgos-clef-home-{}", std::process::id()));
    let project = home.join("project");
    std::fs::create_dir_all(&project).unwrap();
    std::env::set_var("HOME", &home);
    std::env::remove_var(ACCOUNT_SECRET);
    std::env::remove_var(TOKEN_SECRET);

    assert!(Clef::from_project(&project, Settings::default()).is_none());
    let report = missing_report(&project).join("\n");
    assert!(
        report.contains(ACCOUNT_SECRET) && report.contains(TOKEN_SECRET),
        "{report}"
    );

    std::env::set_var(ACCOUNT_SECRET, "0123456789abcdef0123456789abcdef");
    assert!(
        Clef::from_project(&project, Settings::default()).is_none(),
        "token still missing"
    );
    std::env::set_var(TOKEN_SECRET, "fake-token-value-0001");
    assert!(Clef::from_project(&project, Settings::default()).is_some());
    assert!(missing_report(&project).is_empty());
    let _ = std::fs::remove_dir_all(&home);
}
