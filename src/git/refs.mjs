// Typed transport only; authority and Git policy remain in Rust.
import { failIfInside } from '../holder-lock/hot-guard.mjs';
import { loadNativeAddon, withNativeLocks } from './native.mjs';
function outsideGate() {
  failIfInside('Git refs');
}
export function createGitRefs(options, loaderOptions) {
  outsideGate();
  const native = loadNativeAddon(loaderOptions);
  const port = new native.GitRefs(options.stateRoot, options.repoPath, options.trustedMain, options.writer);
  const facade = {};
  for (const method of ['ensureBranch', 'advanceRef', 'deleteRef', 'fastForwardCheckedOut']) {
    facade[method] = (args = {}, held = []) => {
      outsideGate();
      return withNativeLocks(native, held, loans => port.call(method, args, loans));
    };
  }
  return Object.freeze(facade);
}
