// The identity consumer of the Event Store: the shared directory of other
// machines' sessions. Its fold, signature check, cache path and the refusal of
// an empty fgosDir belong to the Rust identity crate (packages/identity/rust/src/shared.rs),
// reached through the native door; there is no second rule here. A rebuild drops
// that cache, so the next identity read folds the stream again and checks every
// signature again.
import { identityDoor } from '../util/session-identity.mjs';

/** The consumer registry's rebuild port: the view is empty until an identity read refolds it. */
export function rebuildFromStore({ fgosDir }) {
  // The caller hands over the main checkout's .fgos; the crate refuses a missing one by name.
  identityDoor().dropDirectoryCache(typeof fgosDir === 'string' ? fgosDir : '');
  return { entries: [], dropped: [] };
}
