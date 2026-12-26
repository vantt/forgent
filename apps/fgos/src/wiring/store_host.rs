//! What this program hands the store it opens: the declarations each owner keeps beside its component, and the one
//! command the installer runs after it activated this release.

use fgos_store_core::{declaration::Declarations, error::Error};
use fgos_store_open::{convert, store_status, Conversion, Setup, StoreForm};
use serde_json::json;

/// The declaration documents, each kept by the component whose events it declares.
const DECLARATIONS: &[&str] = &[
    include_str!("../../../../packages/work-state/contracts/event-streams.v1.json"),
    include_str!("../../../../packages/identity/contracts/identity-event-streams.v1.json"),
    include_str!("../../../../packages/choice/contracts/event-streams.v1.json"),
    include_str!("../../../../packages/mailbox/contracts/event-streams.v1.json"),
    include_str!("../../../../packages/supervision/contracts/event-streams.v1.json"),
    include_str!("../../../../packages/component-authority/contracts/event-streams.v1.json"),
    include_str!("../../../../packages/questions/contracts/question-event-streams.v1.json"),
    include_str!("../../../../packages/human-gate/contracts/human-gate-event-streams.v1.json"),
    include_str!("../../../../packages/work-item/contracts/work-item-event-streams.v1.json"),
];

pub fn setup() -> Result<Setup, Error> {
    let mut declarations = Declarations::new();
    for document in DECLARATIONS {
        declarations.add_document(document)?;
    }
    Ok(Setup {
        declarations,
        ..Setup::default()
    })
}

/// The exit status of a conversion the way back's hold marker stops. The installer keeps this release active on it,
/// because only this release can remove the marker.
const HELD: i32 = 3;

/// `fgos internal store convert`: the store of the clone of the working directory into the database. Exit 0 also
/// where there is nothing to convert.
pub fn convert_main(args: &[String]) -> i32 {
    if !args.is_empty() {
        eprintln!("usage: fgos internal store convert");
        return 2;
    }
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(e) => {
            eprintln!("store convert: {e}");
            return 1;
        }
    };
    match convert(&cwd, None, &mut |_| ()) {
        Ok(done) => {
            println!("{}", answer(done));
            0
        }
        Err(e) => {
            eprintln!("{e}");
            let held = matches!(
                store_status(&cwd, None),
                Ok(Some(status)) if status.held && status.form == StoreForm::Files
            );
            if held {
                HELD
            } else {
                1
            }
        }
    }
}

fn answer(done: Conversion) -> serde_json::Value {
    match done {
        Conversion::Converted(made) => json!({
            "result": "converted",
            "cloneId": made.clone_id,
            "events": made.events,
            "skipped": made.skipped,
        }),
        Conversion::AlreadyConverted => json!({"result": "already-converted"}),
        Conversion::NothingToConvert => json!({"result": "nothing-to-convert"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_consumer_the_old_store_registers_is_declared_to_the_new_one() {
        let manifest: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../packages/store/contracts/consumers.v1.json"
        ))
        .unwrap();
        assert_eq!(
            manifest["consumers"].as_array().unwrap().len(),
            DECLARATIONS.len()
        );
        let repository = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for consumer in manifest["consumers"].as_array().unwrap() {
            let file = consumer["contractFile"].as_str().unwrap();
            let text = std::fs::read_to_string(repository.join(file)).unwrap();
            assert!(DECLARATIONS.contains(&text.as_str()), "{file}");
        }
        setup().unwrap();
    }
}
