//! The broad-root guard shared by the verbs that act on one project (`fgos init`, `fgos uninstall`).

use fgos_host_runtime::CategorisedRefusal;
use std::path::Path;

/// A project root no verb may act on as a project: the filesystem root, the person's home directory, or a directory
/// that contains it. Refused as a missing precondition before anything is read, created or removed. Each verb names
/// itself in `verb`.
pub fn refuse_broad_root(
    verb: &str,
    root: &Path,
    home: Option<&Path>,
) -> Result<(), CategorisedRefusal> {
    match fgos_distribution::uninstall::broad_root(root, home) {
        Some(what) => Err(CategorisedRefusal::new(
            "precondition",
            format!(
                "refusing to {verb} from {}: it is {what}; run {verb} inside a project",
                root.display()
            ),
        )),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_root_that_is_the_filesystem_root_home_or_a_directory_holding_home_is_refused_naming_the_verb(
    ) {
        let outer = fgos_process::test_support::temp_dir().join("fgos-broad-root-outer");
        let home = outer.join("people/me");
        let project = home.join("work/project");
        let filesystem_root = Path::new(std::path::MAIN_SEPARATOR_STR);
        for verb in ["init", "uninstall"] {
            for (label, root) in [
                ("filesystem root", filesystem_root),
                ("home", home.as_path()),
                ("ancestor of home", outer.as_path()),
            ] {
                let refusal = refuse_broad_root(verb, root, Some(&home)).unwrap_err();
                assert_eq!(refusal.category, "precondition", "{verb} {label}");
                assert_eq!(refusal.exit_code(), 2, "{verb} {label}");
                assert!(
                    refusal
                        .message
                        .contains(&format!("refusing to {verb} from")),
                    "{verb} {label}: {}",
                    refusal.message
                );
                assert!(
                    refusal
                        .message
                        .contains(&format!("run {verb} inside a project")),
                    "{verb} {label}: {}",
                    refusal.message
                );
            }
            assert!(
                refuse_broad_root(verb, &project, Some(&home)).is_ok(),
                "{verb} project under home"
            );
            assert!(
                refuse_broad_root(verb, &project, None).is_ok(),
                "{verb} home unknown"
            );
        }
    }
}
