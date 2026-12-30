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
  '19edd18edede0332dca5450b4918790e7077f8874de29951a8e398b1fb3418cf',
  'ad6063894d06a6a1abbd130a0d57a6ba9052d9cff14363085d86ba661c70793b',
  'a71a7e20bddbf8dd01cdae48534e0f12a08624ce6edbc73ad86bf335aec6ec1b',
]) {
  if (!html.includes(required)) {
    throw new Error(`Missing dashboard endpoint or disclosure: ${required}`);
  }
}

console.log(`Dashboard checks passed (${scripts.length} inline script).`);
