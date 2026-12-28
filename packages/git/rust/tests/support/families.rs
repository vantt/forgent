//! A table shaped like the ones the owners hand in: events under `event-seal`, and three families that left it.

use fgos_git::RefFamily;

const fn claim(prefix: &'static str) -> RefFamily {
    RefFamily {
        retired_lock: Some("event-seal"),
        published: true,
        remote: true,
        remote_delete: true,
        ..RefFamily::local(prefix, "claim-ref")
    }
}

pub const FAMILIES: &[RefFamily] = &[
    RefFamily {
        published: true,
        ..RefFamily::local("refs/fgos/events/", "event-seal")
    },
    claim("refs/fgos/claims/plan/"),
    claim("refs/fgos/claims/discussion/"),
    RefFamily {
        retired_lock: Some("event-seal"),
        published: true,
        remote: true,
        ..RefFamily::local("refs/fgos/presence/", "presence-ref")
    },
    RefFamily {
        retired_lock: Some("event-seal"),
        remote: true,
        remote_replace: true,
        ..RefFamily::local("refs/fgos/mail-bodies/", "mail-body-ref")
    },
    RefFamily {
        published: true,
        remote: true,
        ..RefFamily::local("refs/fgos/allocator/seat", "allocator-seat-ref")
    },
    RefFamily {
        published: true,
        ..RefFamily::local("refs/fgos/legacy", "event-seal")
    },
    RefFamily {
        local_delete: true,
        ..RefFamily::local("refs/fgos/branch-events/", "event-seal")
    },
];
