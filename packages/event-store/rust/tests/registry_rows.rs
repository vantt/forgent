use fgos_event_store::{
    layout::Layout,
    locks::{lock_path, APPEND_NAME, APPEND_RANK, SEAL_NAME, SEAL_RANK},
};
use serde_json::Value;
#[test]
fn rust_paths_names_and_ranks_match_shared_registry() {
    let v: Value = serde_json::from_str(include_str!(
        "../../../holder-lock/contracts/lock-registry.v1.json"
    ))
    .unwrap();
    let tmp = std::env::temp_dir();
    let layout = Layout::from_common_dir(Some(&tmp)).unwrap();
    for (name, rank, seal) in [
        (APPEND_NAME, APPEND_RANK, false),
        (SEAL_NAME, SEAL_RANK, true),
    ] {
        let row = v["locks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["name"] == name)
            .unwrap();
        assert_eq!(row["rank"], rank);
        assert_eq!(row["kind"], "mutex");
        assert_eq!(row["scope"], "repo");
        assert_eq!(row["owner"], "event-store");
        // The registry writes `/` between components; Windows joins them with `\`, and a verbatim root keeps `/` as a
        // character, so the registry path is rebuilt component by component under the root.
        let relative = row["v3Path"]
            .as_str()
            .unwrap()
            .strip_prefix("<eventOpenRoot>/")
            .unwrap();
        assert_eq!(
            relative
                .split('/')
                .fold(layout.root.clone(), |path, part| path.join(part)),
            lock_path(&layout, seal)
        );
        assert!(v["ranks"][rank.to_string()]["kinds"]
            .as_array()
            .unwrap()
            .iter()
            .any(|k| k == "mutex"));
    }
}
