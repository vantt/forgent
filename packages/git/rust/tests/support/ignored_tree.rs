// Linux only, like the suites that include it: the tree is deeper than `PATH_MAX`, so every level is
// created and opened by its own name through a directory descriptor instead of a joined path. The
// names imported by an including suite are reused; nothing is imported here.

/// The bound a full ignored listing of this tree passes: the driver's 64 MiB path limit.
const LISTING_BOUND: usize = 64 << 20;
/// Levels of the ignored tree and the bytes of each level's name, giving a 3,380-byte leaf path.
const LEVELS: usize = 14;
const NAME_BYTES: usize = 240;
/// Empty files in the deepest level, giving a full listing of about 70 MB.
const FILES: usize = 20_800;

fn c_name(bytes: &[u8]) -> std::ffi::CString {
    std::ffi::CString::new(bytes).unwrap()
}

fn make_dir(dir: &impl std::os::unix::io::AsRawFd, child: &str) {
    let name = c_name(child.as_bytes());
    if unsafe { libc::mkdirat(std::os::unix::io::AsRawFd::as_raw_fd(dir), name.as_ptr(), 0o755) } != 0 {
        panic!("mkdirat {child}: {}", std::io::Error::last_os_error());
    }
}

fn open_child(
    dir: &impl std::os::unix::io::AsRawFd,
    child: &str,
    flags: libc::c_int,
    mode: libc::mode_t,
) -> std::os::unix::io::OwnedFd {
    let name = c_name(child.as_bytes());
    let fd = unsafe {
        libc::openat(
            std::os::unix::io::AsRawFd::as_raw_fd(dir),
            name.as_ptr(),
            flags,
            mode,
        )
    };
    if fd < 0 {
        panic!("openat {child}: {}", std::io::Error::last_os_error());
    }
    unsafe { std::os::unix::io::FromRawFd::from_raw_fd(fd) }
}

/// A level's name: `NAME_BYTES` bytes, distinct per level.
fn level_name(level: usize) -> String {
    let mut name = format!("d{level:02}");
    while name.len() < NAME_BYTES {
        name.push('n');
    }
    name
}

/// The checkout's own exclude file, resolved by Git so that a linked worktree reaches the directory
/// its registrations share.
fn exclude_file(root: &std::path::Path) -> std::path::PathBuf {
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "rev-parse",
            "--path-format=absolute",
            "--git-path",
            "info/exclude",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "rev-parse --git-path info/exclude: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    std::path::PathBuf::from(String::from_utf8(output.stdout).unwrap().trim())
}

/// Fills the checkout at `root` with `FILES` empty files under the directory `ignored`, `LEVELS`
/// levels deep, ignores that directory in the checkout's own exclude file, and returns the length of
/// Git's full ignored listing of the checkout. That length must pass `LISTING_BOUND`, so a caller
/// reading the listing fails on the bound and never on a fixture that quietly shrank.
fn deep_ignored_tree(root: &std::path::Path, ignored: &str) -> usize {
    let parent = std::fs::File::open(root).unwrap();
    make_dir(&parent, ignored);
    let mut dir = open_child(
        &parent,
        ignored,
        libc::O_RDONLY | libc::O_DIRECTORY,
        0,
    );
    for level in 0..LEVELS {
        let name = level_name(level);
        make_dir(&dir, &name);
        dir = open_child(&dir, &name, libc::O_RDONLY | libc::O_DIRECTORY, 0);
    }
    for file in 0..FILES {
        let name = format!("f{file:05}");
        drop(open_child(
            &dir,
            &name,
            libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL,
            0o644,
        ));
    }
    let exclude = exclude_file(root);
    let mut patterns = std::fs::read(&exclude).unwrap_or_default();
    patterns.extend_from_slice(format!("{ignored}/\n").as_bytes());
    std::fs::write(&exclude, patterns).unwrap();
    let listed = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "ls-files",
            "--others",
            "--ignored",
            "--exclude-standard",
            "-z",
        ])
        .output()
        .unwrap();
    assert!(
        listed.status.success(),
        "ls-files --ignored: {}",
        String::from_utf8_lossy(&listed.stderr)
    );
    assert!(
        listed.stdout.len() > LISTING_BOUND,
        "the full ignored listing is {} bytes, not over {LISTING_BOUND}",
        listed.stdout.len()
    );
    listed.stdout.len()
}
