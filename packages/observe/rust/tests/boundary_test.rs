use std::process::Command;

#[test]
fn test_observe_dependency_boundary() {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1"])
        .output()
        .expect("failed to run cargo metadata");
    assert!(output.status.success());

    let json: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("failed to parse cargo metadata output");

    let packages = json["packages"]
        .as_array()
        .expect("expected packages array");
    let observe_pkg = packages
        .iter()
        .find(|p| p["name"] == "fgos-observe")
        .expect("fgos-observe package not found");

    let deps = observe_pkg["dependencies"]
        .as_array()
        .expect("expected dependencies array");
    let internal_fgos_deps: Vec<&str> = deps
        .iter()
        .filter_map(|d| d["name"].as_str())
        .filter(|name| name.starts_with("fgos-"))
        .collect();

    // Observe depends only on the host runtime and on six foundation crates
    // that sit below it: durable file (the one no-follow open of a store
    // shard), session identity (the single writer-identity authority), holder
    // lock (the one kernel-lock port), Git (its repository reads go through
    // the Git component in-process), Secrets (observe redacts friction detail
    // with the Secrets crate's RedactionSet, the survivor the Authority map
    // names), Config (the seam that turns a project's declared secrets into
    // that set); never on domain or substrate crates.
    let mut internal_fgos_deps = internal_fgos_deps;
    internal_fgos_deps.sort_unstable();
    assert_eq!(
        internal_fgos_deps,
        vec![
            "fgos-config",
            "fgos-durable-file",
            "fgos-git",
            "fgos-holder-lock",
            "fgos-host-runtime",
            "fgos-identity",
            "fgos-secrets",
        ],
        "fgos-observe must not depend on domain/substrate crates directly"
    );
}
