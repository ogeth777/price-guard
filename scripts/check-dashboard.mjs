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
  '3786ce9be8e01f1dd03aa551d8f64097317408db11b2212e7779da2bf531b5cc',
  'fb4a2450342211af205bae34e26d78da62da2037db718c776682dcad0f39a301',
  '267e5167acd0fc75a022fa2f0a4dbda7acc13cb6a670b7acae1b81f08c5bd4ee',
]) {
  if (!html.includes(required)) {
    throw new Error(`Missing dashboard endpoint or disclosure: ${required}`);
  }
}

console.log(`Dashboard checks passed (${scripts.length} inline script).`);
