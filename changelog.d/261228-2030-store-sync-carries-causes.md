- Fixed: `fgos events sync` no longer fails with `store-gap: written after events the place lacks` when this clone wrote after
  another clone's events that are not on git yet: it publishes them together with its own.
