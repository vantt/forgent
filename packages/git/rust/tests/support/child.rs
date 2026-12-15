// The `--exact` name of a child test declared in the module that includes this fragment.
//
// `include!` expands these bytes in the including module, so `module_path!()` here names that module. libtest
// filters on the path from the crate root, so the binary's own name (`all::` in the aggregate binary, the file's
// own target name in a file that keeps one) comes off the front: a joined `land_crash_matrix` answers to
// `land_crash_matrix::crash_child`.
fn child_name(test: &str) -> String {
    match module_path!().split_once("::") {
        Some((_binary, path)) => format!("{path}::{test}"),
        None => test.to_owned(),
    }
}
