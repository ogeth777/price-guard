import { readFileSync } from 'node:fs';
import vm from 'node:vm';

const html = readFileSync(new URL('../public/offline.html', import.meta.url), 'utf8');
const match = html.match(/<script\b[^>]*>([\s\S]*?)<\/script>/i);
if (!match) throw new Error('Offline demo inline script not found.');

const elements = new Map();
const getElement = (id) => {
  if (!elements.has(id)) {
    elements.set(id, {
      id,
      textContent: '',
      innerHTML: '',
      style: {},
      dataset: {},
      classList: { toggle() {} },
    });
  }
  return elements.get(id);
};
const buttons = ['safe', 'stale', 'dispersion', 'invalid', 'malformed'].map((key) => ({
  dataset: { scenario: key },
  classList: { toggle() {} },
  addEventListener() {},
}));
const context = vm.createContext({
  document: {
    getElementById: getElement,
    querySelectorAll: () => buttons,
  },
  console,
});
vm.runInContext(match[1], context);

const expected = {
  safe: ['Safe', 'SAFE'],
  stale: ['Stale', 'BLOCKED · UnsafePrice'],
  dispersion: ['Dispersion', 'BLOCKED · UnsafePrice'],
  invalid: ['Invalid', 'BLOCKED · UnsafePrice'],
  malformed: ['Safe', 'BLOCKED · InvalidReport'],
};

for (const [key, [status, consumerPrefix]] of Object.entries(expected)) {
  vm.runInContext(`render(${JSON.stringify(key)})`, context);
  const actualStatus = getElement('status').textContent;
  const actualConsumer = getElement('consumer').textContent;
  if (actualStatus !== status || !actualConsumer.startsWith(consumerPrefix)) {
    throw new Error(`${key}: expected ${status}/${consumerPrefix}, got ${actualStatus}/${actualConsumer}`);
  }
  if (key === 'dispersion' && !getElement('deviation').textContent.includes('416 bps')) {
    throw new Error(`Dispersion fixture did not calculate 416 bps: ${getElement('deviation').textContent}`);
  }
}

console.log('Offline fixture runtime checks passed (5 scenarios).');
