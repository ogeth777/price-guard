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
  '3786ce9be8e01f1dd03aa551d8f64097317408db11b2212e7779da2bf531b5cc',
  'bd5e8caaf8112cd465ad96cc9a831dd8d0b938c8367403eb36000847937dbd31',
  'f5670550ff94be4b79d9a815fce40a702d1e26368563db5738c6dfca6df65643',
]) {
  if (!html.includes(required)) {
    throw new Error(`Missing dashboard endpoint or disclosure: ${required}`);
  }
}

console.log(`Dashboard checks passed (${scripts.length} inline script).`);
