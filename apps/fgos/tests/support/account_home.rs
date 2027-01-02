//! The account home of a test's processes. `fgos` finds what belongs to the whole machine (the message bus, the
//! projects `fgosd` lists) under the account's own home, which the account database names, not `HOME`. A process
//! that loads this shim (built here with `cc`, through `LD_PRELOAD`) is told the home [`VARIABLE`] names, so nothing of
//! the real account is read or written. No product code has a switch for this.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The variable that names the home.
pub const VARIABLE: &str = "FGOS_TEST_ACCOUNT_HOME";

const SHIM: &str = r#"
#define _GNU_SOURCE
#include <errno.h>
#include <pwd.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

/* The account database of a test process: its home is the one the test names. */
int getpwuid_r(uid_t uid, struct passwd *pw, char *buf, size_t len, struct passwd **result) {
    const char *home = getenv("FGOS_TEST_ACCOUNT_HOME");
    *result = NULL;
    if (home == NULL) return ENOENT;
    size_t need = strlen(home) + 1;
    if (len < need + 2) return ERANGE;
    memcpy(buf, home, need);
    buf[need] = 'u';
    buf[need + 1] = 0;
    memset(pw, 0, sizeof *pw);
    pw->pw_uid = uid;
    pw->pw_gid = getgid();
    pw->pw_dir = buf;
    pw->pw_name = buf + need;
    pw->pw_passwd = buf + need + 1;
    pw->pw_gecos = buf + need + 1;
    pw->pw_shell = "/bin/sh";
    *result = pw;
    return 0;
}
"#;

/// The built shim.
pub fn shim() -> &'static Path {
    static SHIM_FILE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    SHIM_FILE.get_or_init(|| {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
        let source = dir.join(format!("account-home-{}.c", std::process::id()));
        let library = source.with_extension("so");
        fs::write(&source, SHIM).unwrap();
        let built = Command::new("cc")
            .args(["-shared", "-fPIC", "-o"])
            .arg(&library)
            .arg(&source)
            .status()
            .expect("a C compiler");
        assert!(built.success());
        library
    })
}
