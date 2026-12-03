// Typed transport: every call carries the caller's verified native loans.
import { refuseUnderHotLock } from './inspect.mjs';
import { loadNativeAddon, withNativeLocks } from './native.mjs';
export function createGitSafeRestore(options, loaderOptions) {
  const outside = () => refuseUnderHotLock('Git SafeRestore');
  outside();
  const native = loadNativeAddon(loaderOptions);
  const port = new native.GitSafeRestore(options.stateRoot, options.repoPath, options.trustedMain, options.writer);
  return Object.freeze(Object.fromEntries(['preview', 'apply', 'recover', 'listSnapshot', 'extractPath', 'acknowledge'].map(method => [method, (args, held = []) => {
    outside(); return withNativeLocks(native, held, loans => port.call(method, args, loans));
  }])));
}
