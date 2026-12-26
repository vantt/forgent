//! The table of ref families. Git names no ref of another component: each owner declares its own rows (prefix, lock
//! and rights) and the host hands the table in, to a publication authority or to the driver's Remote port.

/// One family of refs one owner publishes under one lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefFamily {
    /// The refs of the family: a namespace ending in `/`, or one exact ref name.
    pub prefix: &'static str,
    /// The lock registry row that guards a local publication of these refs. The port refuses any other pairing.
    pub lock: &'static str,
    /// The lock an earlier release bound these refs' recovery records to, or none. Records under it are finished by
    /// [`crate::drain_ref_chains`].
    pub retired_lock: Option<&'static str>,
    /// The publication port may push and mirror these refs.
    pub published: bool,
    /// The Remote port may list, mirror and push these refs; each is one path segment under the prefix.
    pub remote: bool,
    /// A local ref of the family may be deleted by compare-and-swap.
    pub local_delete: bool,
    /// The ref may be deleted on the remote under an exact lease.
    pub remote_delete: bool,
    /// The ref is reset to a new root by its owner, so the remote may replace it under an exact lease.
    pub remote_replace: bool,
}

impl RefFamily {
    /// A family with no rights beyond local publication under `lock`.
    pub const fn local(prefix: &'static str, lock: &'static str) -> Self {
        Self {
            prefix,
            lock,
            retired_lock: None,
            published: false,
            remote: false,
            local_delete: false,
            remote_delete: false,
            remote_replace: false,
        }
    }
    /// Whether `name` is a ref of this family. A Remote family holds exactly one segment under its namespace.
    pub fn holds(&self, name: &str) -> bool {
        if !self.prefix.ends_with('/') {
            return name == self.prefix;
        }
        name.strip_prefix(self.prefix)
            .is_some_and(|rest| !rest.is_empty() && !(self.remote && rest.contains('/')))
    }
    /// The fetch refspec that mirrors the family under `refs/fgos/remotes/<remote>/`.
    pub fn fetch_mapping(&self, remote: &str) -> String {
        format!(
            "+{}*:{}*",
            self.prefix,
            mirror_of(remote, self.prefix).unwrap_or_default()
        )
    }
}

/// The mirror of `name` (under `refs/fgos/`) for `remote`.
pub(crate) fn mirror_of(remote: &str, name: &str) -> Option<String> {
    name.strip_prefix("refs/fgos/")
        .map(|rest| format!("refs/fgos/remotes/{remote}/{rest}"))
}

/// The row of `table` that holds `name`.
pub fn ref_family_of<'a>(table: &'a [RefFamily], name: &str) -> Option<&'a RefFamily> {
    table.iter().find(|family| family.holds(name))
}
