import { readFileSync } from 'node:fs';

const packageJson = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8'));
const cargo = readFileSync(new URL('../src-tauri/Cargo.toml', import.meta.url), 'utf8');
const tauri = JSON.parse(readFileSync(new URL('../src-tauri/tauri.conf.json', import.meta.url), 'utf8'));
const fallback = readFileSync(new URL('../ui/main.js', import.meta.url), 'utf8').match(/const FALLBACK_VER = '([^']+)'/)?.[1];
const cargoVersion = cargo.match(/^version\s*=\s*"([^"]+)"/m)?.[1];
const versions = { package: packageJson.version, cargo: cargoVersion, tauri: tauri.version, frontendFallback: fallback };
const unique = new Set(Object.values(versions));
if (Object.values(versions).some(v => !v) || unique.size !== 1) {
  console.error('Version mismatch:', versions);
  process.exit(1);
}
console.log(`Version files agree: ${packageJson.version}`);
