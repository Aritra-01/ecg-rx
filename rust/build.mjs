// Builds the static site: compile the wasm, run wasm-bindgen, assemble `site/`.
//
//   node rust/build.mjs
//
// The toolchain on this machine is the GNU Rust build with no MinGW, so the
// linker helpers and the prebuilt wasm-bindgen live outside PATH: this script
// puts them there itself (ADR-008).
import { execFileSync } from 'node:child_process';
import { cpSync, mkdirSync, readdirSync, readFileSync, writeFileSync, existsSync, rmSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { homedir } from 'node:os';

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, '..');
const app = join(here, 'app');
const site = join(here, 'site');
const wasmBindgenDir = join(homedir(), '.dsh', 'tools', 'wasm-bindgen', 'wasm-bindgen-0.2.130-x86_64-pc-windows-msvc');
const toolchainBin = join(homedir(), '.rustup', 'toolchains', 'stable-x86_64-pc-windows-gnu', 'bin');
const mingwBin = join(process.env.LOCALAPPDATA ?? '', 'Microsoft', 'WinGet', 'Packages', 'BrechtSanders.WinLibs.POSIX.MSVCRT_Microsoft.Winget.Source_8wekyb3d8bbwe', 'mingw64', 'bin');
const cargo = join(toolchainBin, 'cargo.exe');

const env = {
  ...process.env,
  PATH: `${wasmBindgenDir};${mingwBin};${toolchainBin};${process.env.PATH ?? ''}`,
};

const run = (command, args, cwd) => {
  console.log(`$ ${command} ${args.join(' ')}`);
  execFileSync(command, args, { cwd, env, stdio: 'inherit' });
};

// 1. wasm
run(cargo, ['build', '--release', '--target', 'wasm32-unknown-unknown'], app);

// 2. bindings
const wasm = join(app, 'target', 'wasm32-unknown-unknown', 'release', 'ecg_rx_app.wasm');
if (!existsSync(wasm)) throw new Error(`wasm not found: ${wasm}`);
rmSync(join(site, 'pkg'), { recursive: true, force: true });
mkdirSync(join(site, 'pkg'), { recursive: true });
run(join(wasmBindgenDir, 'wasm-bindgen.exe'), ['--target', 'web', '--out-dir', join(site, 'pkg'), '--out-name', 'ecg_rx_app', wasm], app);

// 3. pages, styles, assets
const pages = readdirSync(repo).filter((name) => name.endsWith('.html'));
for (const page of pages) {
  const source = readFileSync(join(repo, page), 'utf8');
  let css = extractStyle(source);
  const stylesheet = page.replace(/\.html$/, '.css');
  if (css.trim().length === 0) {
    // After the cutover the repository's own page is the built shell: its styles
    // already live in the sibling stylesheet, so reuse that instead of shipping an
    // empty file (a <style> block only exists before the first build).
    const existing = join(repo, stylesheet);
    if (existsSync(existing)) css = readFileSync(existing, 'utf8');
  }
  const shell = source
    .replace(/<style[\s\S]*?<\/style>\s*/i, `<link rel="stylesheet" href="${stylesheet}">\n`)
    .replace(/<script(?![^>]*\bsrc=)[^>]*>[\s\S]*?<\/script>/gi, `<script type="module">import init from './pkg/ecg_rx_app.js'; init().catch((error) => console.error('ecg-rx: failed to start', error));</script>\n`);
  writeFileSync(join(site, page), shell);
  writeFileSync(join(site, stylesheet), css);
  console.log(`assembled ${page} + ${stylesheet}`);
}
for (const asset of ['assets', 'favicon.svg']) {
  if (existsSync(join(repo, asset))) {
    cpSync(join(repo, asset), join(site, asset), { recursive: true });
    console.log(`copied ${asset}`);
  }
}

function extractStyle(html) {
  const blocks = [...html.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/gi)];
  return blocks.map((match) => match[1]).join('\n');
}
