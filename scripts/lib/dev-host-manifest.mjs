// The staged dev host's release manifest and environment: one shape for `npm run fgos:dev` and the
// `npm test` environment, so FGOS_ACTIVE_MANIFEST_PATH always names a complete release manifest.
//
// The manifest is a schema version 2 release (the shape a real release has): the checkout is the release root and the
// content payload (`components.payload.root` "."), and the staged host and addon are files inside it. A version 2
// release carries no addon component, so the addon the repository's scripts still load is described beside the
// manifest, in DEV_ADDON_FILE; a real release has none, and a script run from one refuses as `git-addon-not-shipped`.
import fs from 'node:fs';
import path from 'node:path';
import { computeArtifactDigest, contentPayloadDigest, hashFile, nativeAddonComponent } from './release-artifact.mjs';

/** The dev addon's descriptor, written in the manifest's own directory. */
export const DEV_ADDON_FILE = 'native-addon.json';

/** Environment of the staged dev host. FGOS_HOST_BIN names the staged host itself, so a Node client
 * under `npm run fgos:dev` resolves the working-tree host and never the activated one. */
export function devHostEnv(baseEnv, { fgosBin, checkoutRoot, manifestPath }) {
  return {
    ...baseEnv,
    FGOS_HOST_BIN: fgosBin,
    FGOS_ACTIVE_RELEASE_PATH: checkoutRoot,
    FGOS_ACTIVE_MANIFEST_PATH: manifestPath,
  };
}

/**
 * The complete release manifest of a dev host: the checkout is the release root and its content payload, `fgosBin`
 * and `addonFile` are staged files inside it, and so is each domain pack binary of `packBins` (`{ coding: <file> }`),
 * named in `entries.packs` (a pack that did not build is simply absent: the host answers `pack-not-shipped`).
 */
export function devHostManifest({ checkoutRoot, fgosBin, addonFile, packBins = {} }) {
  const relative = (file) => path.relative(checkoutRoot, file).split(path.sep).join('/');
  const binaryRelative = relative(fgosBin);
  const packs = Object.fromEntries(Object.entries(packBins).map(([pack, file]) => [pack, relative(file)]));
  const files = [
    { path: relative(addonFile), kind: 'file', digest: hashFile(addonFile), mode: '644', class: 'immutable-runtime' },
    { path: binaryRelative, kind: 'file', digest: hashFile(fgosBin), mode: '755', class: 'native-host' },
    ...Object.values(packBins).map((file) => ({ path: relative(file), kind: 'file', digest: hashFile(file), mode: '755', class: 'native-host' })),
  ].sort((a, b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
  const manifestWithoutDigest = {
    schemaVersion: 2,
    entries: { fgos: binaryRelative, ...(Object.keys(packs).length ? { packs } : {}) },
    capabilities: ['git-wal-v1'],
    components: { payload: { root: '.', digest: contentPayloadDigest(files, '.') } },
    target: { os: process.platform, arch: process.arch },
    stateSchemas: { read: ['2'], write: ['2'], migrations: [] },
    files,
  };
  return { ...manifestWithoutDigest, artifactDigest: computeArtifactDigest(manifestWithoutDigest) };
}

/** The descriptor of the dev addon at `addonFile` (its release-relative path, digest and ABI provenance). */
export function devAddonDescriptor({ checkoutRoot, addonFile }) {
  return nativeAddonComponent(addonFile, path.relative(checkoutRoot, addonFile).split(path.sep).join('/'), checkoutRoot);
}

/** `manifest` with `addon` as its addon component, the shape the addon loader reads, or unchanged without one. */
export function withDevAddon(manifest, addon) {
  return addon ? { ...manifest, components: { ...manifest.components, nativeAddon: addon } } : manifest;
}

/**
 * Writes the dev host's manifest at `manifestPath` and the addon descriptor beside it through `write(file, text)`
 * (a plain write unless given), and returns both.
 */
export function writeDevHostRelease(manifestPath, { checkoutRoot, fgosBin, addonFile, packBins = {} }, write = (file, text) => fs.writeFileSync(file, text)) {
  const manifest = devHostManifest({ checkoutRoot, fgosBin, addonFile, packBins });
  const addon = devAddonDescriptor({ checkoutRoot, addonFile });
  write(manifestPath, `${JSON.stringify(manifest, null, 2)}\n`);
  write(path.join(path.dirname(manifestPath), DEV_ADDON_FILE), `${JSON.stringify(addon, null, 2)}\n`);
  return { manifest, addon };
}

/** The staged manifest at `manifestPath` as the addon loader reads it: with the dev addon beside it as its addon
 * component. A script that loads a staged addon by descriptor reads the manifest through this, never by hand. */
export function readStagedManifest(manifestPath) {
  return withDevAddon(JSON.parse(fs.readFileSync(manifestPath, 'utf8')), readDevAddon(manifestPath));
}

/** The dev addon descriptor written beside the manifest at `manifestPath`, or null when there is none. */
export function readDevAddon(manifestPath) {
  try {
    return JSON.parse(fs.readFileSync(path.join(path.dirname(manifestPath), DEV_ADDON_FILE), 'utf8'));
  } catch {
    return null;
  }
}
