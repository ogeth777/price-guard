import { readFileSync } from 'node:fs';
import vm from 'node:vm';

const html = readFileSync(new URL('../public/index.html', import.meta.url), 'utf8');
const scripts = [...html.matchAll(/<script\b[^>]*>([\s\S]*?)<\/script>/gi)].map((match) => match[1]);

if (scripts.length === 0) {
  throw new Error('No inline dashboard script found.');
}

for (const [index, source] of scripts.entries()) {
  try {
    new vm.Script(source, { filename: `dashboard-inline-${index + 1}.js` });
  } catch (error) {
    throw new Error(`Dashboard inline script ${index + 1} failed syntax check: ${error.message}`);
  }
}

for (const required of [
  '/api/guard',
  '/api/lending-guard',
  'RPC simulation',
  'Real on-chain invocation evidence',
  'pinned Testnet Price Guard',
  'LendingGuard.config()',
  'mode=oracles',
  'InvalidAddress',
  '3c4bf652370e71d8097ed4f1f83c94ed9a08ff41fa5aa1e2ef9701c113347696',
  'afbb28ae0e1dfb0dde373aa2bab95ac18ab6f380e3156b061b27c1817eea5596',
  '62990d62b7808ab7e4ceafc3129d20c1d7d0bf321869dcef68e001dd861e970e',
  '436de224d31dff01ddeca9fb798de07f7c3f53e4575cda98f10cb00b8f0a694d',
]) {
  if (!html.includes(required)) {
    throw new Error(`Missing dashboard endpoint or disclosure: ${required}`);
  }
}

console.log(`Dashboard checks passed (${scripts.length} inline script).`);
