import { spawnSync } from 'node:child_process';

/**
 * Returns the `tar` CLI arguments that store archive member `from` as `to`.
 * Detects GNU tar vs bsdtar from `tar --version` rather than `process.platform`,
 * since Windows may have either implementation on PATH.
 *
 * @param {string} from
 * @param {string} to
 * @returns {string[]}
 */
export function tarRenameArgs(from, to) {
  const probe = spawnSync('tar', ['--version'], { encoding: 'utf8' });
  if (probe.error) throw probe.error;
  if (probe.status !== 0) {
    throw new Error(`tar --version exited with status ${probe.status}: ${probe.stderr}`);
  }
  const version = `${probe.stdout ?? ''}\n${probe.stderr ?? ''}`;
  const pattern = `,^${from}$,${to},`;
  if (/GNU tar/i.test(version)) return [`--transform=s${pattern}`];
  if (/bsdtar|libarchive/i.test(version)) return ['-s', pattern];
  throw new Error(`Unsupported tar implementation from 'tar --version': ${version.trim()}`);
}
