// Typed transport; Rust owns every effect and authority check.
import { failIfInside } from '../holder-lock/hot-guard.mjs';
import { loadNativeAddon, withNativeLocks } from './native.mjs';
export function createGitScopedCommit(options, loaderOptions) {
  const outside = () => failIfInside('Git ScopedCommit');
  outside();
  const native = loadNativeAddon(loaderOptions);
  const port = new native.GitScopedCommit(options.stateRoot, options.repoPath, options.trustedMain, options.writer);
  return Object.freeze(Object.fromEntries(['worktreeState', 'preflight', 'commit', 'recover'].map(method => [method, (args = {}, held = []) => {
    outside();
    return withNativeLocks(native, held, loans => port.call(method, args, loans));
  }])));
}
