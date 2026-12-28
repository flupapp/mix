import { readFileSync, statSync } from 'node:fs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

const fonts = [
  ['Geist', 'Geist-Regular', 400],
  ['Geist', 'Geist-SemiBold', 600],
  ['Geist', 'Geist-Bold', 700],
  ['Geist Mono', 'GeistMono-Regular', 400],
];

test('built site serves the four mapped WOFF2 fonts within the size budget', () => {
  const css = readFileSync('dist/style.css', 'utf8');
  let total = 0;
  for (const [family, name, weight] of fonts) {
    assert.ok(css.includes(`font-family:${family};src:url('/assets/${name}.woff2') format('woff2');font-weight:${weight}`));
    const path = `dist/assets/${name}.woff2`;
    assert.equal(readFileSync(path).subarray(0, 4).toString(), 'wOF2');
    total += statSync(path).size;
  }
  assert.doesNotMatch(css, /\.ttf(?:['"?#)]|$)/i);
  assert.ok(total <= 531304 * 0.7, `web fonts total ${total} bytes`);
});
