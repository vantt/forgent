// sha256-digest.mjs -- `sha256:<hex>` of a value's RFC 8785 bytes (or of a string as given), the digest the Rust
// contracts' vectors carry; canonical JSON comes from the canonical-json crate through the addon.
import crypto from 'node:crypto';
import { canonicalJson } from '../../scripts/lib/native-door.mjs';

export { canonicalJson };

export function computeSha256Digest(value) {
  const serialized = typeof value === 'string' ? value : canonicalJson(value);
  return `sha256:${crypto.createHash('sha256').update(serialized).digest('hex')}`;
}
