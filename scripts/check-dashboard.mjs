import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync } from 'node:fs';

const read = (relativePath) => readFileSync(new URL(`../${relativePath}`, import.meta.url), 'utf8');
const exists = (relativePath) => existsSync(new URL(`../${relativePath}`, import.meta.url));

const html = read('public/index.html');
const manifestText = read('demo/onchain-current.json');
const manifest = JSON.parse(manifestText);
const packageJson = JSON.parse(read('package.json'));
const vercelJson = JSON.parse(read('vercel.json'));

const priceGuard = 'CCI54PCZUTMUYYOOVWDUI4NR2EETRHYX44ESASJYNVQS7VKDQVCDNAAH';
const lendingGuard = 'CDMFIOZ6GZYF7KHLDDJAFMWFMFQ4LYS4B2VAELGMW6TTZE6EWKTRKBHK';
const previousLendingGuard = 'CC32M3MH2SHDLHXKJGPU24TSWS4D4VOXN5R6ULTB4R6NNRGFVT43PGTH';
const pins = {
  reflector: 'CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63',
  chainlink: 'CBUF6IADAWPWIDWRTHJNINKXHG2UTIQ6TU2F2HRAXWAI7OT3KJPKK6O4',
  redstone: 'CA4ANRUJLWRNEY6JT46LP2O7YM2R7HJWYWWIQUPW3WQEYXTV7GHIPC3L',
};

assert.equal(manifest.price_guard.contract_id, priceGuard);
assert.equal(manifest.lending_guard.contract_id, lendingGuard);
assert.equal(manifest.previous_lending_guard.contract_id, previousLendingGuard);
assert.deepEqual(manifest.price_guard.config, {
  ...pins,
  output_decimals: 8,
  max_deviation_bps: 100,
  max_age_seconds: 7200,
});
for (const section of ['lending_guard', 'previous_lending_guard']) {
  assert.deepEqual(manifest[section].config, { price_guard: priceGuard, ...pins });
  assert.equal('config_verification' in manifest[section], false);
}
assert.equal(manifest.lending_guard.risk_policy.max_deviation_bps, 100);
assert.equal(manifest.lending_guard.risk_policy.max_age_seconds, 7200);

const dashboardHashes = [
  '3c4bf652370e71d8097ed4f1f83c94ed9a08ff41fa5aa1e2ef9701c113347696',
  'afbb28ae0e1dfb0dde373aa2bab95ac18ab6f380e3156b061b27c1817eea5596',
  '62990d62b7808ab7e4ceafc3129d20c1d7d0bf321869dcef68e001dd861e970e',
  '436de224d31dff01ddeca9fb798de07f7c3f53e4575cda98f10cb00b8f0a694d',
  '8c961f17b6ef29825af6eb12b1aebab553151c7bdb39cea5595f236633025636',
  '7075d7cf0699e444b92478f5693d2c3e1b06b1779b03e70d122c37d9f4613209',
  'c6082b933b44a0f59e95d62db9eddad0702c00320d554913d265c18b948c25a1',
  '781d5e2055e0722cde9954d2569ae6c478be2ba456177a2a5076ab108ae7daa5',
];
for (const hash of dashboardHashes) {
  assert.ok(html.includes(hash), `Dashboard is missing transaction hash ${hash}`);
  assert.ok(manifestText.includes(hash), `Manifest is missing transaction hash ${hash}`);
}
for (const id of [priceGuard, lendingGuard]) {
  assert.ok(html.includes(id), `Dashboard is missing contract ID ${id}`);
  assert.ok(manifestText.includes(id), `Manifest is missing contract ID ${id}`);
}

const evidenceFiles = readdirSync(new URL('../demo/', import.meta.url))
  .filter((name) => name.startsWith('onchain') && name.endsWith('.json'));
assert.ok(evidenceFiles.includes('onchain-current.json'));
for (const name of evidenceFiles) {
  const text = read(`demo/${name}`);
  JSON.parse(text);
  assert.doesNotMatch(
    text,
    /config_verification|negative_simulation|negative_simulations|simulation|offline/i,
    `Simulation-only evidence remains in demo/${name}`,
  );
}

const removedAssets = [
  'api/index.mjs',
  'demo/current-report.json',
  'demo/generate_demo.py',
  'demo/lending-guard-current.json',
  'demo/price-guard-demo.mp4',
  'demo/requirements.txt',
  'demo/safe-report.json',
  'public/offline.html',
  'scripts/check-config.mjs',
  'scripts/check-offline-demo.mjs',
];
for (const relativePath of removedAssets) {
  assert.equal(exists(relativePath), false, `Removed asset still exists: ${relativePath}`);
}

const publicTextFiles = [
  'server.mjs',
  'public/index.html',
  'demo/README.md',
  'README.md',
  'SUBMISSION.md',
  'DORAHACKS_SUBMISSION.md',
  'HACKATHON_CHECKLIST.md',
  'INTEGRATION.md',
  'contracts/price_guard/README.md',
  '.env.example',
  'vercel.json',
  'package.json',
  '.github/workflows/ci.yml',
];
for (const relativePath of publicTextFiles) {
  assert.doesNotMatch(
    read(relativePath),
    /simulat|offline|negative_simulation|config_verification|generate_demo|price-guard-demo|RPC simulation/i,
    `Stale simulation/offline material remains in ${relativePath}`,
  );
}
for (const relativePath of ['server.mjs', 'public/index.html', 'vercel.json']) {
  assert.doesNotMatch(
    read(relativePath),
    /stellar-sdk|soroban-testnet|\/api\//i,
    `RPC/API runtime reference remains in ${relativePath}`,
  );
}
assert.equal(packageJson.dependencies, undefined);
assert.equal(packageJson.devDependencies, undefined);
assert.equal(vercelJson.rewrites, undefined);
assert.equal(vercelJson.outputDirectory, 'public');

console.log(`Static evidence checks passed: ${evidenceFiles.length} JSON records, real IDs/hashes, source-backed config, no simulation assets.`);
