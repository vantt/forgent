//! The domain pack manifest reader (`fgos_host_runtime::packs`): the one place every shape rule of
//! `domain-pack.v1` is enforced. New file: the module is new.

use fgos_host_runtime::packs::{self, PackManifest};

const PERSONAS: &[&str] = &["head", "lead", "planner"];

const GOOD: &str = "\
contract: domain-pack.v1
name: demo
version: 0.1.0
binary: fgos-demo
verbs:
  - name: tool
    invoke: fgos demo tool <run|show>
    description: A demo verb.
    subcommands:
      run:
        description: Run it.
        parameters:
          type: object
          properties:
            fast:
              type: boolean
            target:
              type: string
      show:
        description: Show it.
permissions:
  planner:
    - prefix: demo tool show
      decision: allow
      read: true
";

fn scene(text: &str) -> std::path::PathBuf {
    let root =
        std::env::temp_dir().join(format!("fgos-packs-{}-{}", std::process::id(), text.len()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("domains/demo")).unwrap();
    std::fs::write(root.join("domains/demo/pack.yaml"), text).unwrap();
    root
}

fn refused(text: &str) -> &'static str {
    packs::parse(text, "demo", PERSONAS).unwrap_err().code
}

#[test]
fn a_pack_manifest_loads_its_verbs_and_rows_and_each_malformed_one_is_refused_by_name() {
    let root = scene(GOOD);
    let manifest: PackManifest = packs::load(&root, "demo", PERSONAS).unwrap();
    assert_eq!(manifest.binary, "fgos-demo");
    assert_eq!(manifest.verb_names(), ["tool"]);
    assert!(manifest.has("tool", "run") && !manifest.has("tool", "nope"));
    assert_eq!(
        manifest.flags("tool", Some("run")),
        ["dir", "json", "help", "fast", "target"]
    );
    assert_eq!(
        manifest.flags("tool", Some("show")),
        ["dir", "json", "help"]
    );
    assert_eq!(manifest.permissions["planner"].len(), 1);
    assert_eq!(manifest.generated_files, None);
    let generating = packs::parse(
        &format!("{GOOD}generatedFiles: verify.regenerate.files\n"),
        "demo",
        PERSONAS,
    )
    .unwrap();
    assert_eq!(
        generating.generated_files.as_deref(),
        Some("verify.regenerate.files")
    );

    // Missing file, and a name that is not a word is refused before it is joined to a path.
    assert_eq!(
        packs::load(&root, "other", PERSONAS).unwrap_err().code,
        "pack-manifest-missing"
    );
    for name in ["../demo", "de/mo", "Demo", ""] {
        assert_eq!(
            packs::load(&root, name, PERSONAS).unwrap_err().code,
            "pack-manifest-invalid",
            "{name}"
        );
    }
    let _ = std::fs::remove_dir_all(&root);

    assert_eq!(refused("contract: [unclosed\n"), "pack-manifest-invalid");
    assert_eq!(
        refused(&GOOD.replace("domain-pack.v1", "domain-pack.v2")),
        "pack-manifest-invalid"
    );
    assert_eq!(
        refused(&GOOD.replace("name: demo", "name: other")),
        "pack-name-mismatch"
    );
    assert_eq!(
        refused(&GOOD.replace("prefix: demo tool show", "prefix: other tool")),
        "pack-row-outside-namespace"
    );
    assert_eq!(
        refused(&GOOD.replace("prefix: demo tool show", "prefix: demo")),
        "pack-row-outside-namespace"
    );
    assert_eq!(
        refused(&GOOD.replace("prefix: demo tool show", "prefix: 'demo tool '")),
        "pack-row-outside-namespace"
    );
    assert_eq!(
        refused(&GOOD.replace("  planner:\n", "  nobody:\n")),
        "pack-manifest-invalid"
    );
    assert_eq!(
        refused(&GOOD.replace("      read: true\n", "      policy: node\n")),
        "pack-manifest-invalid"
    );
    for bad in ["''", "[a, b]", "7"] {
        assert_eq!(
            refused(&format!("{GOOD}generatedFiles: {bad}\n")),
            "pack-manifest-invalid",
            "{bad}"
        );
    }
    assert_eq!(
        refused(&GOOD.replace(
            "    subcommands:\n",
            "  - name: tool\n    invoke: x\n    description: y\n    subcommands:\n"
        )),
        "pack-manifest-invalid"
    );
}
