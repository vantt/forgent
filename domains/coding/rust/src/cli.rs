//! The pack's own reading of a call: its manifest (`domains/coding/pack.yaml`, embedded, so the binary and the
//! host's doors read one flag table), the verb a call names and the flags that verb's sub-command declares. The host
//! refuses a call outside the table before the pack runs; the pack checks again for a direct run.

use fgos_host_runtime::cli_args::Call;
use fgos_host_runtime::packs::{self, PackManifest};
use std::ffi::OsString;

/// The pack's name: the host's selector and the `domains/<name>/` directory.
pub const PACK: &str = "coding";

/// The manifest text, as shipped beside the binary.
const MANIFEST: &str = include_str!("../../pack.yaml");

/// The embedded manifest. It ships no permission rows (the host judges rows; a row here would be refused), so no
/// persona is named.
pub fn manifest() -> PackManifest {
    packs::parse(MANIFEST, PACK, &[]).expect("the embedded pack.yaml is a valid domain pack")
}

/// Why a call is not one the manifest declares: the usage line printed with exit `validation`.
pub fn refusal(manifest: &PackManifest, args: &[OsString]) -> Option<String> {
    // `args[0]` is the verb, as a host verb's selector is.
    let call = Call::new(args);
    let verbs = manifest.verb_names();
    let verb = args.first().map(|verb| verb.to_string_lossy());
    let Some(verb) = verb.as_deref().filter(|verb| verbs.contains(verb)) else {
        return Some(format!(
            "pack-verb-unknown: fgos {PACK} takes one of: {}",
            verbs.join(", ")
        ));
    };
    let subs = manifest.subs(verb);
    let sub = call.sub_word();
    if !subs.is_empty() && !sub.is_some_and(|sub| subs.contains(&sub)) {
        return Some(format!(
            "pack-verb-unknown: fgos {PACK} {verb} takes one of: {}",
            subs.join(", ")
        ));
    }
    let flags = manifest.flags(verb, sub.filter(|_| !subs.is_empty()));
    let allowed: Vec<&str> = flags.iter().map(String::as_str).collect();
    call.flag_outside(&allowed).map(|flag| {
        format!(
            "pack-verb-unknown: unknown flag \"--{flag}\" for \"fgos {PACK} {verb}{}\"",
            sub.map(|sub| format!(" {sub}")).unwrap_or_default()
        )
    })
}
