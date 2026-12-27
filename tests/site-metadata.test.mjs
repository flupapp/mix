import { readFileSync, statSync } from 'node:fs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

test('built homepage advertises its canonical URL and large social image', () => {
  const html = readFileSync('dist/index.html', 'utf8');
  assert.match(html, /<link\s+rel="canonical"\s+href="https:\/\/mix\.flup\.app\/"\s*\/?\s*>/);
  assert.match(html, /<meta\s+name="twitter:card"\s+content="summary_large_image"\s*\/?\s*>/);
  const image = html.match(/<meta\s+property="og:image"\s+content="https:\/\/mix\.flup\.app(\/assets\/[^"?#]+)"/);
  assert.ok(image, 'missing local Open Graph image URL');
  assert.ok(statSync(`dist${image[1]}`).size > 0);
});
