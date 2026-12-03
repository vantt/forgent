// Typed transport only; authority and Git policy remain in Rust.
import { refuseUnderHotLock } from './inspect.mjs';
import { loadNativeAddon, withNativeLocks } from './native.mjs';
function outsideGate() {
  refuseUnderHotLock('Git remote');
}
export function createGitRemote(options, loaderOptions) {
  outsideGate();
  const native = loadNativeAddon(loaderOptions);
  const port = new native.GitRemote(options.stateRoot, options.repoPath, options.trustedMain, options.writer);
  return Object.freeze({
    pushRefs(args = {}, held = []) {
      outsideGate();
      return withNativeLocks(native, held, loans => port.call('pushRefs', args, loans));
    },
  });
}
