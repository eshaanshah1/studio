#!/usr/bin/env node
/**
 * Keep Studio's shared cargo build folder (`build-dir` in .cargo/config.toml) bounded:
 * `node scripts/sweep-cargo.mjs`. Every worktree's setup starts it in the background.
 *
 * Cargo never deletes from a build folder. Each worktree (Rune is a path dependency inside it), feature set and
 * test build compiles its own copy of a crate under a new `-<hash>`, each leaves incremental caches of its crates,
 * and other targets (wasm32) and profiles get folders of their own; the old copies stay forever. This deletes a copy
 * whole (a crate's files in deps/, its .fingerprint/ and build/ folders, or one incremental cache), in every target
 * and profile, once nothing has read it for MAX_AGE, then the least recently read copies until the folder is under
 * CAP. Cargo reads a
 * dependency's .rmeta and fingerprint on every build that uses it, and APFS records reads (at most daily), so
 * "read" is the newer of a file's access and modify times. A copy deleted too soon costs a rebuild, mostly from
 * sccache.
 *
 * It runs only while no build holds the folder, under cargo's own lock, and at most once an hour.
 */
import { spawnSync } from 'node:child_process';
import { existsSync, lstatSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';

const DAY = 24 * 60 * 60 * 1000;
const MAX_AGE = 3 * DAY;
const CAP = 20e9;
const EVERY = 60 * 60 * 1000;
// Object files a debug build kept for its debug info before the dev profile packed it into a .dSYM. A branch cut
// before that change still leaves them; nothing reads them once the build linked.
const OBJECT_AGE = DAY;

const root = join(process.env.CARGO_HOME ?? join(homedir(), '.cargo'), 'build', 'studio');
/** Every profile folder cargo made: `<root>/<profile>` and `<root>/<target>/<profile>` (wasm32's, a custom profile's), known by their deps/. */
function profilesIn(dir, depth) {
  if (!existsSync(dir)) return [];
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (!lstatSync(path).isDirectory()) return [];
    if (existsSync(join(path, 'deps'))) return [path];
    return depth > 0 ? profilesIn(path, depth - 1) : [];
  });
}
const profiles = profilesIn(root, 1);
const stamp = join(root, 'sweep.log');

if (!process.env.FOUNDRY_SWEEP_LOCKED) {
  if (profiles.length === 0) process.exit(0);
  if (existsSync(stamp) && Date.now() - statSync(stamp).mtimeMs < EVERY) process.exit(0);
  // Node has no flock(2); Perl's is the one cargo takes, so a build and a sweep never overlap. Each lock is taken
  // without waiting and kept open across the exec back into this script.
  const lock = `$^F = 255; use Fcntl ':flock';
    for my $f (@ARGV[0 .. $#ARGV - 2]) { open(my $h, '>>', $f) or exit 0; flock($h, LOCK_EX | LOCK_NB) or exit 0; push @h, $h; }
    exec @ARGV[-2, -1];`;
  const locks = profiles.map((p) => join(p, '.cargo-build-lock'));
  const run = spawnSync('perl', ['-e', lock, ...locks, process.execPath, process.argv[1]], {
    stdio: 'inherit',
    env: { ...process.env, FOUNDRY_SWEEP_LOCKED: '1' },
  });
  process.exit(run.status ?? 1);
}

/** Total bytes and newest access or modify time under a path. */
function measure(path) {
  const st = lstatSync(path);
  let size = st.isFile() ? st.size : 0;
  let used = Math.max(st.atimeMs, st.mtimeMs);
  if (st.isDirectory()) {
    for (const name of readdirSync(path)) {
      const inner = measure(join(path, name));
      size += inner.size;
      used = Math.max(used, inner.used);
    }
  }
  return { size, used };
}

const HASH = /-([0-9a-f]{16})(?=$|[.-])/;
const now = Date.now();
const copies = new Map();
let objects = 0;

for (const profile of profiles) {
  // A crate's incremental cache is one folder per worktree and feature set (`Foundry-0fnww36ml3npp`), no hash shared
  // with its deps/ files: each is a copy of its own, read on every build of that tree.
  const incremental = join(profile, 'incremental');
  if (existsSync(incremental)) {
    for (const name of readdirSync(incremental)) {
      const path = join(incremental, name);
      const { size, used } = measure(path);
      copies.set(`${path}`, { paths: [path], size, used });
    }
  }
  for (const dir of ['deps', '.fingerprint', 'build']) {
    const parent = join(profile, dir);
    if (!existsSync(parent)) continue;
    for (const name of readdirSync(parent)) {
      const path = join(parent, name);
      if (name.endsWith('.rcgu.o')) {
        const st = lstatSync(path);
        if (now - st.mtimeMs > OBJECT_AGE) {
          objects += st.size;
          rmSync(path, { force: true });
          continue;
        }
      }
      const hash = name.match(HASH)?.[1];
      if (!hash) continue;
      const key = `${profile}:${hash}`;
      const copy = copies.get(key) ?? { paths: [], size: 0, used: 0 };
      const { size, used } = measure(path);
      copy.paths.push(path);
      copy.size += size;
      copy.used = Math.max(copy.used, used);
      copies.set(key, copy);
    }
  }
}

let total = [...copies.values()].reduce((sum, c) => sum + c.size, 0);
const before = total + objects;
let removed = 0;
for (const copy of [...copies.values()].sort((a, b) => a.used - b.used)) {
  if (now - copy.used <= MAX_AGE && total <= CAP) break;
  for (const path of copy.paths) rmSync(path, { recursive: true, force: true });
  total -= copy.size;
  removed++;
}

const gb = (n) => `${(n / 1e9).toFixed(1)} GB`;
writeFileSync(
  stamp,
  `${new Date(now).toISOString()} ${gb(before)} -> ${gb(total)}: ${removed} of ${copies.size} crate copies, ${gb(objects)} of stale objects\n`,
);
