//! The pack lane: `fgos <pack> <verb> [<sub>] ...` for a domain pack the active release ships (`entries.packs` of
//! its verified manifest, `domains/<pack>/pack.yaml` under its payload root). The call passes the same invocation
//! doors as a native verb (unknown sub-command or flag, root resolution, untrusted checkouts, fault records) over a
//! route descriptor built from the pack's own manifest, then runs the pack's binary with the argv after the pack
//! name, the resolved project as `--dir` when the caller named none (before a bare `--`, so the words after it reach
//! the pack unchanged), this host as `FGOS_HOST_BIN` and the state root pinned; stdio is inherited and the pack's
//! exit status is the call's.
//!
//! The same manifests feed the head permission table (`load_pack_rows`), the help door (`help.rs`), the land door's
//! generated files (`shipped_all`), and the declared plan models (`plan_models`) the plan-file guard and the plan
//! content check (`ask_plan_check`) read.

use crate::invocation_doors::{self, Ended};
use crate::legacy_exec::resolve_payload;
use crate::routing::{self, Call, CommandRouteDescriptor};
use fgos_host_runtime::child_env::HOST_BIN_VAR;
use fgos_host_runtime::exit_codes;
use fgos_host_runtime::packs::{self, PackManifest, PackRefusal, PlanModelDecl};
use fgos_session_host::permissions::PackRows;
use fgos_supervision::plan_guard::PlanModel;
use std::collections::HashMap;
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// A shipped pack: its binary and its manifest.
pub struct Shipped {
    pub binary: PathBuf,
    pub manifest: PackManifest,
}

/// Pack `name` as the active release ships it: `pack-not-shipped` when the release names no such pack (or no
/// release could be verified), else its manifest as `packs::load` reads it, whose `binary` must name the shipped
/// file.
pub fn shipped(name: &str) -> Result<Shipped, PackRefusal> {
    let not_shipped = |detail: String| PackRefusal {
        code: "pack-not-shipped",
        detail,
    };
    let payload = resolve_payload().map_err(|why| {
        not_shipped(format!(
            "no verified release to find pack '{name}' in: {why}"
        ))
    })?;
    let binary = payload.packs.get(name).cloned().ok_or_else(|| {
        not_shipped(format!(
            "the active release ships no pack '{name}' (its manifest's entries.packs)"
        ))
    })?;
    let personas = fgos_session_host::permissions::compiled_personas();
    let personas: Vec<&str> = personas.iter().map(String::as_str).collect();
    let manifest = packs::load(&payload.root, name, &personas)?;
    let file = binary
        .file_name()
        .map(|file| file.to_string_lossy().into_owned())
        .unwrap_or_default();
    let stem = file
        .strip_suffix(std::env::consts::EXE_SUFFIX)
        .filter(|_| !std::env::consts::EXE_SUFFIX.is_empty())
        .unwrap_or(&file);
    if stem != manifest.binary {
        return Err(PackRefusal {
            code: "pack-manifest-invalid",
            detail: format!(
                "pack '{name}' names binary '{}' but the release ships '{file}'",
                manifest.binary
            ),
        });
    }
    Ok(Shipped { binary, manifest })
}

/// Every pack the active release ships, each as `shipped` reads it, in name order. A release with no packs, or none
/// to verify, ships none. The one walk over the shipped packs: the head permission table and the land door use it.
pub fn shipped_all() -> Vec<(String, Result<Shipped, PackRefusal>)> {
    let Ok(payload) = resolve_payload() else {
        return Vec::new();
    };
    payload
        .packs
        .keys()
        .map(|name| (name.clone(), shipped(name)))
        .collect()
}

/// The plan models the shipped packs declare (`planModel`), each with the pack that declares it, read from one
/// [`shipped_all`] walk. An invalid pack is refused with its own code, as the land door's generated-files read refuses
/// it; no verified release, no pack, or no pack with a model is none. Two models whose globs can name the same file
/// are refused `pack-manifest-invalid`, naming both packs: the guard would otherwise depend on pack order.
pub fn plan_models(
    shipped: &[(String, Result<Shipped, PackRefusal>)],
) -> Result<Vec<(String, PlanModelDecl)>, PackRefusal> {
    let mut models: Vec<(String, PlanModelDecl)> = Vec::new();
    for (name, pack) in shipped {
        let pack = pack.as_ref().map_err(Clone::clone)?;
        let Some(model) = &pack.manifest.plan_model else {
            continue;
        };
        let segments = |glob: &str| glob.split('/').map(str::to_owned).collect::<Vec<_>>();
        if let Some((other, theirs)) = models.iter().find(|(_, theirs)| {
            fgos_write_scope::globs_meet(&segments(&theirs.files), &segments(&model.files))
        }) {
            return Err(PackRefusal {
                code: "pack-manifest-invalid",
                detail: format!(
                    "the plan models of packs '{other}' ({}) and '{name}' ({}) can name the same file",
                    theirs.files, model.files
                ),
            });
        }
        models.push((name.clone(), model.clone()));
    }
    Ok(models)
}

/// The plan-file guard's view of declared models: their glob and `contract:` id.
pub fn guard_models(models: &[(String, PlanModelDecl)]) -> Vec<PlanModel> {
    models
        .iter()
        .map(|(_, model)| PlanModel {
            contract: model.contract.clone(),
            files: model.files.clone(),
        })
        .collect()
}

/// Runs the check verb of the plan model that covers `plan_file` (repository-relative, `plans/<dir>/plan.md` for the
/// coding pack) as `<pack> <check...> <args...> --dir <dir> --json`, `stdin` written to it when given, answering as
/// [`capture`]. `None` when no shipped pack declares a model covering the file; an invalid pack is `Err`.
pub fn ask_plan_check(
    plan_file: &str,
    args: &[&str],
    stdin: Option<&[u8]>,
    dir: &Path,
) -> Result<Option<Output>, String> {
    let shipped = shipped_all();
    let models = plan_models(&shipped).map_err(|refusal| refusal.to_string())?;
    let Some(at) = guard_models(&models)
        .iter()
        .position(|model| model.covers(plan_file))
    else {
        return Ok(None);
    };
    let (pack, model) = &models[at];
    let Some(Ok(pack_shipped)) = shipped
        .iter()
        .find(|(name, _)| name == pack)
        .map(|(_, pack)| pack.as_ref())
    else {
        return Ok(None);
    };
    let argv: Vec<&str> = model
        .check
        .iter()
        .map(String::as_str)
        .chain(args.iter().copied())
        .collect();
    capture_shipped(pack_shipped, &argv, stdin, dir).map(Some)
}

/// The head permission rows and read verbs of every pack the active release ships, one result per pack, for
/// `fgos_session_host::permissions::install_pack_loader`.
pub fn load_pack_rows() -> Vec<(String, Result<PackRows, String>)> {
    shipped_all()
        .into_iter()
        .map(|(name, pack)| {
            let rows = pack
                .map(|pack| PackRows {
                    pack: name.clone(),
                    reads: pack.manifest.read_leaves(),
                    rows: pack.manifest.permissions,
                })
                .map_err(|refusal| refusal.to_string());
            (name, rows)
        })
        .collect()
}

/// The route of one pack verb, `<pack> <verb>`, as the invocation doors read a native verb's: its sub-commands and
/// each one's flags from the pack's manifest, the store and owner of the pack's own route.
fn verb_route(
    pack: &CommandRouteDescriptor,
    manifest: &PackManifest,
    verb: &str,
) -> CommandRouteDescriptor {
    let subs = manifest.subs(verb);
    let (subcommands, subcommand_flags, accepted_flags) = if subs.is_empty() {
        (None, None, Some(manifest.flags(verb, None)))
    } else {
        let by_sub: HashMap<String, Vec<String>> = subs
            .iter()
            .map(|sub| (sub.to_string(), manifest.flags(verb, Some(sub))))
            .collect();
        (Some(true), Some(by_sub), None)
    };
    CommandRouteDescriptor {
        selector: format!("{} {verb}", pack.selector),
        operation_id: None,
        owner_path: pack.owner_path.clone(),
        compatibility_tests: pack.compatibility_tests.clone(),
        subcommands,
        accepted_flags,
        subcommand_flags,
        store: pack.store.clone(),
        mutates_store: None,
        store_child: None,
        storeless: None,
        retired_flags: None,
        argv_tail: None,
        pack: None,
    }
}

/// Runs `fgos <pack> ...` and returns the exit status. `cli_args[0]` is the pack's selector.
pub fn run(route: &CommandRouteDescriptor, pack: &str, cli_args: &[OsString]) -> i32 {
    let shipped = match shipped(pack) {
        Ok(shipped) => shipped,
        Err(refusal) => {
            eprintln!("fgos: {refusal}");
            return exit_codes::precondition();
        }
    };
    let verbs = shipped.manifest.verb_names();
    let call = Call::new(cli_args);
    let verb = match call.sub_word() {
        Some(verb) if verbs.contains(&verb) => verb.to_owned(),
        other => {
            let message = routing::sub_verb_refusal(&route.selector, &verbs, other);
            eprintln!("fgos: {message}");
            if let Some(path) =
                invocation_doors::record_unknown_verb(&route.selector, cli_args, &message)
            {
                eprintln!("fgos: invocation fault recorded to {}", path.display());
            }
            return exit_codes::validation();
        }
    };
    let verb_route = verb_route(route, &shipped.manifest, &verb);
    let rest = &cli_args[1..];
    let verb_call = Call::new(rest);
    let doors = invocation_doors::Doors::new(
        &verb_route,
        &verb_call,
        cli_args,
        &invocation_doors::StoreLifecycle,
    );
    let entered = match doors.enter() {
        Ok(entered) => entered,
        Err(refused) => return refused.report(),
    };
    let mut argv: Vec<OsString> = rest.to_vec();
    if let (None, Ok(project)) = (verb_call.named_dir(), &entered.project) {
        let at = argv.iter().position(|a| a == "--").unwrap_or(argv.len());
        argv.splice(
            at..at,
            [OsString::from("--dir"), project.clone().into_os_string()],
        );
    }
    let ended = match host_child(&shipped.binary).args(&argv).status() {
        Ok(status) => Ended {
            code: exit_code(status),
            failure: None,
        },
        Err(error) => {
            let message = format!(
                "pack '{pack}' could not start: {}: {error}",
                shipped.binary.display()
            );
            eprintln!("fgos: error: {message}");
            Ended {
                code: exit_codes::unexpected(),
                failure: Some(message),
            }
        }
    };
    doors.leave(&entered, &ended);
    ended.code
}

/// What `<pack> <args...> --dir <dir> --json` answered, `stdin` written to its standard input when given: its exit
/// status, stdout and stderr, so a host verb reads the report of a pack that answered "no" too. `None` when the
/// active release ships no such pack; a pack that could not be started is `Err`.
pub fn capture(
    pack: &str,
    args: &[&str],
    stdin: Option<&[u8]>,
    dir: &Path,
) -> Result<Option<Output>, String> {
    match shipped(pack) {
        Ok(shipped) => capture_shipped(&shipped, args, stdin, dir).map(Some),
        Err(refusal) if refusal.code == "pack-not-shipped" => Ok(None),
        Err(refusal) => Err(refusal.to_string()),
    }
}

/// [`capture`] of a pack already read.
fn capture_shipped(
    shipped: &Shipped,
    args: &[&str],
    stdin: Option<&[u8]>,
    dir: &Path,
) -> Result<Output, String> {
    let started = |error: std::io::Error| format!("{}: {error}", shipped.binary.display());
    let mut child = host_child(&shipped.binary)
        .args(args)
        .arg("--dir")
        .arg(dir)
        .arg("--json")
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(started)?;
    if let (Some(bytes), Some(mut pipe)) = (stdin, child.stdin.take()) {
        // A pack that ends before it reads its input answers through its exit status; the pipe closes on drop.
        let _ = pipe.write_all(bytes);
    }
    child.wait_with_output().map_err(started)
}

/// A child process of this host: the pack calls back into this host (`FGOS_HOST_BIN`) and reads the same state root.
fn host_child(program: &Path) -> Command {
    let mut command = Command::new(program);
    if let Ok(host) = std::env::current_exe() {
        command.env(HOST_BIN_VAR, host);
    }
    let (state_root, _) = fgos_holder_lock::state_root();
    command.env(fgos_holder_lock::state_root::PINNED_ROOT_ENV, state_root);
    command
}

/// The exit status a child ended with; a child ended by a signal is an unexpected failure.
fn exit_code(status: std::process::ExitStatus) -> i32 {
    status.code().unwrap_or_else(exit_codes::unexpected)
}
