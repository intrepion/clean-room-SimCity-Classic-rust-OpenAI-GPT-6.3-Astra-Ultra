import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { join } from 'node:path';

const target = process.env.CARGO_TARGET_DIR || 'target';
const local = join(target, 'tools', 'bin', process.platform === 'win32' ? 'wasm-bindgen.exe' : 'wasm-bindgen');
const cli = existsSync(local) ? local : 'wasm-bindgen';
if (execFileSync(cli, ['--version'], { encoding: 'utf8' }).trim() !== 'wasm-bindgen 0.2.130') {
  throw new Error('Install wasm-bindgen-cli 0.2.130 to match Cargo.lock.');
}
const triple = 'wasm32-unknown-unknown';
execFileSync('cargo', ['build', '--locked', '--release', '--target', triple, '--target-dir', target], { stdio: 'inherit' });
execFileSync(cli, [
  '--target', 'web',
  '--out-dir', 'src/generated',
  join(target, triple, 'release', 'ebbstreet_web.wasm'),
], { stdio: 'inherit' });
