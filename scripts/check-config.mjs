import assert from 'node:assert/strict';
import { verifyConfig } from '../server.mjs';

const priceGuard = 'CCI54PCZUTMUYYOOVWDUI4NR2EETRHYX44ESASJYNVQS7VKDQVCDNAAH';
const reflector = 'CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63';
const chainlink = 'CBUF6IADAWPWIDWRTHJNINKXHG2UTIQ6TU2F2HRAXWAI7OT3KJPKK6O4';
const redstone = 'CA4ANRUJLWRNEY6JT46LP2O7YM2R7HJWYWWIQUPW3WQEYXTV7GHIPC3L';
const substituted = 'CCXTBREDHR2SRDXJ3JNDOTVASE4PQNPNSTSX6YDIJ6VBSZKC2BWPASBM';

const guard = {
  reflector,
  chainlink,
  redstone,
  output_decimals: 8,
  max_deviation_bps: 100,
  // Soroban u64 values are stringified by jsonSafe; this is intentional.
  max_age_seconds: '7200',
};
const consumer = { price_guard: priceGuard, reflector, chainlink, redstone };

const verified = verifyConfig(guard, consumer);
assert.equal(verified.verified, true);
assert.equal(verified.matchesExpectedPins, true);
assert.equal(verified.matchesExpectedThresholds, true);
assert.equal(verified.thresholdChecks.maxAgeSeconds, true);

const staleThreshold = verifyConfig({ ...guard, max_age_seconds: '7201' }, consumer);
assert.equal(staleThreshold.verified, false);
assert.equal(staleThreshold.matchesExpectedThresholds, false);
assert.equal(staleThreshold.thresholdChecks.maxAgeSeconds, false);

const wrongGuard = verifyConfig(guard, { ...consumer, price_guard: substituted });
assert.equal(wrongGuard.verified, false);
assert.equal(wrongGuard.matchesExpectedPins, false);
assert.equal(wrongGuard.pinChecks.priceGuard, false);

console.log('Config verification regression checks passed (u64, threshold and pin cases).');
