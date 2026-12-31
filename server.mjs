import http from 'node:http';
import { readFile, stat } from 'node:fs/promises';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  Account,
  BASE_FEE,
  Contract,
  Networks,
  TransactionBuilder,
  scValToNative,
} from '@stellar/stellar-sdk';
import { Server as RpcServer } from '@stellar/stellar-sdk/rpc';

const ROOT = path.dirname(fileURLToPath(import.meta.url));

// Small, dependency-free .env loader. Existing process environment values win.
try {
  const envFile = readFileSync(path.join(ROOT, '.env'), 'utf8');
  for (const line of envFile.split(/\r?\n/)) {
    const match = line.match(/^\s*([A-Z_][A-Z0-9_]*)\s*=\s*(.*?)\s*$/);
    if (match && process.env[match[1]] === undefined) {
      process.env[match[1]] = match[2].replace(/^(['"])(.*)\1$/, '$2');
    }
  }
} catch (error) {
  if (error.code !== 'ENOENT') throw error;
}

const PUBLIC_DIR = path.join(ROOT, 'public');
const PORT = Number(process.env.PORT || 3000);
const RPC_URL = process.env.STELLAR_RPC_URL || 'https://soroban-testnet.stellar.org';
const CONTRACT_ID = process.env.PRICE_GUARD_CONTRACT_ID || 'CCI54PCZUTMUYYOOVWDUI4NR2EETRHYX44ESASJYNVQS7VKDQVCDNAAH';
const CONSUMER_CONTRACT_ID = process.env.LENDING_GUARD_CONTRACT_ID || 'CDMFIOZ6GZYF7KHLDDJAFMWFMFQ4LYS4B2VAELGMW6TTZE6EWKTRKBHK';
const ORACLE_CONTRACTS = {
  reflector: process.env.REFLECTOR_CONTRACT_ID || 'CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63',
  chainlink: process.env.CHAINLINK_CONTRACT_ID || 'CBUF6IADAWPWIDWRTHJNINKXHG2UTIQ6TU2F2HRAXWAI7OT3KJPKK6O4',
  redstone: process.env.REDSTONE_CONTRACT_ID || 'CA4ANRUJLWRNEY6JT46LP2O7YM2R7HJWYWWIQUPW3WQEYXTV7GHIPC3L',
};
const NETWORK = process.env.STELLAR_NETWORK || 'testnet';
if (NETWORK !== 'testnet') {
  throw new Error('This MVP server currently supports Stellar Testnet only.');
}

// Simulation-only transactions do not need a real account, signature, or fee.
// This is the documented dummy account used by Stellar's read-only examples.
const DUMMY_ACCOUNT = 'GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF';
const rpc = new RpcServer(RPC_URL);

function jsonSafe(value) {
  if (typeof value === 'bigint') return value.toString();
  if (value instanceof Uint8Array) return Array.from(value);
  if (Array.isArray(value)) return value.map(jsonSafe);
  if (value instanceof Map) {
    return Object.fromEntries(Array.from(value.entries()).map(([key, item]) => [key, jsonSafe(item)]));
  }
  if (value && typeof value === 'object') {
    return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, jsonSafe(item)]));
  }
  return value;
}

function errorMessage(error) {
  if (typeof error === 'string') return error;
  if (error instanceof Error) return error.message;
  try {
    return JSON.stringify(error);
  } catch {
    return String(error);
  }
}

function simulationMetadata(simulation) {
  return {
    latestLedger: simulation.latestLedger,
    minResourceFee: simulation.minResourceFee,
    submitted: false,
    source: 'stellar-rpc-simulation',
  };
}

async function simulateContract(contractId, method, args = []) {
  const account = new Account(DUMMY_ACCOUNT, '0');
  const contract = new Contract(contractId);
  const transaction = new TransactionBuilder(account, {
    fee: BASE_FEE,
    networkPassphrase: Networks.TESTNET,
  })
    .addOperation(contract.call(method, ...args))
    .setTimeout(30)
    .build();
  return rpc.simulateTransaction(transaction);
}

function decodeSimulationResult(simulation) {
  if (simulation.error) {
    const error = new Error(`Stellar RPC simulation failed: ${errorMessage(simulation.error)}`);
    error.code = 'RPC_SIMULATION_FAILED';
    throw error;
  }
  if (!simulation.result?.retval) {
    const error = new Error('Stellar RPC returned no contract result.');
    error.code = 'EMPTY_SIMULATION_RESULT';
    throw error;
  }
  return jsonSafe(scValToNative(simulation.result.retval));
}

async function readGuard() {
  if (!CONTRACT_ID) {
    const error = new Error('Price Guard contract is not configured yet.');
    error.statusCode = 503;
    error.code = 'CONTRACT_NOT_CONFIGURED';
    throw error;
  }

  const simulation = await simulateContract(CONTRACT_ID, 'guard_btc');
  const nativeReport = decodeSimulationResult(simulation);
  // Soroban enum values without fields are decoded as a one-item array by
  // scValToNative (for example ["Safe"]). Normalize that for API consumers.
  if (Array.isArray(nativeReport?.status) && nativeReport.status.length === 1) {
    nativeReport.status = nativeReport.status[0];
  }

  return {
    contractId: CONTRACT_ID,
    network: NETWORK,
    functionName: 'guard_btc',
    submitted: false,
    source: 'stellar-rpc-simulation',
    simulation: simulationMetadata(simulation),
    report: nativeReport,
  };
}

async function readConsumer(withOracles = false) {
  if (!CONTRACT_ID || !CONSUMER_CONTRACT_ID) {
    const error = new Error('Price Guard or LendingGuard contract is not configured yet.');
    error.statusCode = 503;
    error.code = 'CONTRACT_NOT_CONFIGURED';
    throw error;
  }

  const priceGuard = new Contract(CONTRACT_ID);
  const functionName = withOracles ? 'safe_median_with_oracles' : 'safe_median';
  const args = withOracles
    ? [
        priceGuard.address().toScVal(),
        new Contract(ORACLE_CONTRACTS.reflector).address().toScVal(),
        new Contract(ORACLE_CONTRACTS.chainlink).address().toScVal(),
        new Contract(ORACLE_CONTRACTS.redstone).address().toScVal(),
      ]
    : [priceGuard.address().toScVal()];
  const simulation = await simulateContract(CONSUMER_CONTRACT_ID, functionName, args);
  const metadata = simulationMetadata(simulation);
  const simulationError = simulation.error ? errorMessage(simulation.error) : '';

  // Unsafe reports and configuration/report errors are intended contract results,
  // not server failures. ConsumerError uses #1, #2 and #3 respectively.
  const unsafePrice = simulationError.includes('Error(Contract, #1)');
  const invalidReport = simulationError.includes('Error(Contract, #2)');
  const invalidAddress = simulationError.includes('Error(Contract, #3)');
  if (unsafePrice || invalidReport || invalidAddress) {
    return {
      contractId: CONSUMER_CONTRACT_ID,
      priceGuardId: CONTRACT_ID,
      network: NETWORK,
      functionName,
      submitted: false,
      source: 'stellar-rpc-simulation',
      status: invalidAddress ? 'InvalidAddress' : invalidReport ? 'InvalidReport' : 'UnsafePrice',
      blocked: true,
      error: simulationError,
      simulation: metadata,
    };
  }

  const medianPrice = decodeSimulationResult(simulation);
  return {
    contractId: CONSUMER_CONTRACT_ID,
    priceGuardId: CONTRACT_ID,
    network: NETWORK,
    functionName,
    submitted: false,
    source: 'stellar-rpc-simulation',
    status: 'Safe',
    blocked: false,
    medianPrice,
    simulation: metadata,
  };
}

function expectedConfig() {
  return {
    contractId: CONTRACT_ID || null,
    lendingGuardContractId: CONSUMER_CONTRACT_ID || null,
    network: NETWORK,
    functionName: 'guard_btc',
    configFunctionName: 'config',
    consumerFunctionName: 'safe_median',
    consumerOracleFunctionName: 'safe_median_with_oracles',
    pinnedAddresses: null,
    outputDecimals: 8,
    maxDeviationBps: 100,
    maxAgeSeconds: 7200,
    oracleContracts: { ...ORACLE_CONTRACTS },
  };
}

export function verifyConfig(guard, consumer) {
  const pinChecks = {
    priceGuard: consumer.price_guard === CONTRACT_ID,
    reflector:
      guard.reflector === ORACLE_CONTRACTS.reflector
      && consumer.reflector === ORACLE_CONTRACTS.reflector,
    chainlink:
      guard.chainlink === ORACLE_CONTRACTS.chainlink
      && consumer.chainlink === ORACLE_CONTRACTS.chainlink,
    redstone:
      guard.redstone === ORACLE_CONTRACTS.redstone
      && consumer.redstone === ORACLE_CONTRACTS.redstone,
  };
  const thresholdChecks = {
    outputDecimals: Number(guard.output_decimals) === 8,
    maxDeviationBps: Number(guard.max_deviation_bps) === 100,
    maxAgeSeconds: Number(guard.max_age_seconds) === 7200,
  };
  const matchesExpectedPins = Object.values(pinChecks).every(Boolean);
  const matchesExpectedThresholds = Object.values(thresholdChecks).every(Boolean);
  return {
    pinChecks,
    thresholdChecks,
    matchesExpectedPins,
    matchesExpectedThresholds,
    verified: matchesExpectedPins && matchesExpectedThresholds,
  };
}

async function readConfig() {
  const expected = expectedConfig();
  if (!CONTRACT_ID || !CONSUMER_CONTRACT_ID) {
    return {
      ...expected,
      configVerification: {
        status: 'not_configured',
        submitted: false,
        error: 'Price Guard or LendingGuard contract is not configured.',
      },
    };
  }

  try {
    const [guardSimulation, consumerSimulation] = await Promise.all([
      simulateContract(CONTRACT_ID, 'config'),
      simulateContract(CONSUMER_CONTRACT_ID, 'config'),
    ]);
    const guard = decodeSimulationResult(guardSimulation);
    const consumer = decodeSimulationResult(consumerSimulation);
    const {
      pinChecks,
      thresholdChecks,
      matchesExpectedPins,
      matchesExpectedThresholds,
      verified,
    } = verifyConfig(guard, consumer);

    return {
      ...expected,
      pinnedAddresses: matchesExpectedPins,
      outputDecimals: Number(guard.output_decimals ?? expected.outputDecimals),
      maxDeviationBps: Number(guard.max_deviation_bps ?? expected.maxDeviationBps),
      maxAgeSeconds: Number(guard.max_age_seconds ?? expected.maxAgeSeconds),
      oracleContracts: {
        reflector: guard.reflector ?? expected.oracleContracts.reflector,
        chainlink: guard.chainlink ?? expected.oracleContracts.chainlink,
        redstone: guard.redstone ?? expected.oracleContracts.redstone,
      },
      configVerification: {
        status: verified ? 'verified' : 'mismatch',
        submitted: false,
        source: 'stellar-rpc-simulation',
        matchesExpectedPins,
        matchesExpectedThresholds,
        checks: { ...pinChecks, ...thresholdChecks },
        observed: {
          priceGuard: guard,
          lendingGuard: consumer,
        },
        simulation: {
          priceGuard: simulationMetadata(guardSimulation),
          lendingGuard: simulationMetadata(consumerSimulation),
        },
      },
    };
  } catch (error) {
    return {
      ...expected,
      configVerification: {
        status: 'unavailable',
        submitted: false,
        error: errorMessage(error),
      },
    };
  }
}

function sendJson(response, statusCode, body) {
  const payload = JSON.stringify(body);
  response.writeHead(statusCode, {
    'content-type': 'application/json; charset=utf-8',
    'cache-control': 'no-store',
    'content-length': Buffer.byteLength(payload),
  });
  response.end(payload);
}

const CONTENT_TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.ico': 'image/x-icon',
};

async function serveStatic(response, pathname) {
  const requested = pathname === '/' ? '/index.html' : pathname;
  const filePath = path.resolve(PUBLIC_DIR, `.${decodeURIComponent(requested)}`);
  if (!filePath.startsWith(`${PUBLIC_DIR}${path.sep}`)) {
    sendJson(response, 403, { error: 'Forbidden' });
    return;
  }

  try {
    const info = await stat(filePath);
    if (!info.isFile()) throw new Error('Not a file');
    const body = await readFile(filePath);
    response.writeHead(200, {
      'content-type': CONTENT_TYPES[path.extname(filePath)] || 'application/octet-stream',
      'cache-control': 'no-cache',
      'content-length': body.length,
    });
    response.end(body);
  } catch {
    sendJson(response, 404, { error: 'Not found' });
  }
}

export async function handleRequest(request, response) {
  const url = new URL(request.url || '/', 'http://preview.local');

  if (url.pathname === '/api/health') {
    sendJson(response, 200, { ok: true, network: NETWORK });
    return;
  }
  if (url.pathname === '/api/config') {
    if (request.method !== 'GET') {
      sendJson(response, 405, { error: 'Method not allowed' });
      return;
    }
    try {
      sendJson(response, 200, await readConfig());
    } catch (error) {
      console.error(error);
      sendJson(response, error.statusCode || 502, {
        error: error.message || 'Unable to read contract configuration',
        code: error.code || 'CONFIG_ERROR',
      });
    }
    return;
  }
  if (url.pathname === '/api/guard') {
    if (request.method !== 'GET') {
      sendJson(response, 405, { error: 'Method not allowed' });
      return;
    }
    try {
      sendJson(response, 200, await readGuard());
    } catch (error) {
      console.error(error);
      sendJson(response, error.statusCode || 502, {
        error: error.message || 'Unable to read Price Guard',
        code: error.code || 'RPC_ERROR',
      });
    }
    return;
  }
  if (url.pathname === '/api/lending-guard') {
    if (request.method !== 'GET') {
      sendJson(response, 405, { error: 'Method not allowed' });
      return;
    }
    const mode = url.searchParams.get('mode') || 'default';
    if (mode !== 'default' && mode !== 'oracles') {
      sendJson(response, 400, { error: 'mode must be default or oracles' });
      return;
    }
    try {
      sendJson(response, 200, await readConsumer(mode === 'oracles'));
    } catch (error) {
      console.error(error);
      sendJson(response, error.statusCode || 502, {
        error: error.message || 'Unable to read LendingGuard',
        code: error.code || 'RPC_ERROR',
      });
    }
    return;
  }
  if (url.pathname.startsWith('/api/')) {
    sendJson(response, 404, { error: 'Not found' });
    return;
  }

  if (request.method !== 'GET' && request.method !== 'HEAD') {
    sendJson(response, 405, { error: 'Method not allowed' });
    return;
  }
  await serveStatic(response, url.pathname);
}

const isMainModule = process.argv[1]
  && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url);

if (isMainModule) {
  const server = http.createServer(handleRequest);
  server.listen(PORT, '0.0.0.0', () => {
    console.log(`Price Guard is listening on 0.0.0.0:${PORT}`);
    console.log(`Stellar network: ${NETWORK}; RPC: ${RPC_URL}`);
    console.log(`Contract: ${CONTRACT_ID || 'not configured'}`);
    console.log(`LendingGuard: ${CONSUMER_CONTRACT_ID || 'not configured'}`);
  });
}
