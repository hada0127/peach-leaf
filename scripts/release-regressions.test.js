import test from 'node:test';
import assert from 'node:assert/strict';
import { JSDOM } from 'jsdom';
import { marked } from 'marked';
import { createNoteSaver } from '../src/renderer/lib/note-saver.js';

const dom = new JSDOM('');
globalThis.window = dom.window;
const { sanitizeMarkdown } = await import('../src/renderer/lib/sanitize-markdown.js');

test('imported Markdown cannot inject executable HTML or URLs', () => {
  const html = sanitizeMarkdown(marked('<img src=x onerror="alert(1)"><script>alert(2)</script>\n\n[unsafe](javascript:alert%281%29)\n\n<iframe srcdoc="<script>alert(3)</script>"></iframe>'));
  const fragment = JSDOM.fragment(html);
  assert.equal(fragment.querySelector('script,iframe,[onerror]'), null);
  assert.equal(fragment.querySelector('a')?.hasAttribute('href'), false);
});

test('sanitizing final custom image output preserves formatting and removes injected attributes', () => {
  const fragment = JSDOM.fragment(sanitizeMarkdown('<h1>Note</h1><img src="data:image/png;base64,AAAA" alt="" onerror="alert(1)" style="width: 120px; height: auto"><p><strong>text</strong></p>'));
  assert.equal(fragment.querySelector('h1').textContent, 'Note');
  assert.equal(fragment.querySelector('strong').textContent, 'text');
  assert.equal(fragment.querySelector('img').getAttribute('src'), 'data:image/png;base64,AAAA');
  assert.equal(fragment.querySelector('img').hasAttribute('onerror'), false);
  assert.match(fragment.querySelector('img').getAttribute('style'), /120px/);
});

test('quit flush saves the latest edit without waiting for debounce', async () => {
  const writes = [];
  const saver = createNoteSaver(async content => { writes.push(content); }, assert.fail);
  saver.schedule('old');
  saver.schedule('latest');
  await saver.flush();
  assert.deepEqual(writes, ['latest']);
});

test('in-flight saves finish in order before quit', async () => {
  const writes = [];
  let release;
  const gate = new Promise(resolve => { release = resolve; });
  const saver = createNoteSaver(async content => {
    if (content === 'first') await gate;
    writes.push(content);
  }, assert.fail);
  saver.schedule('first');
  const first = saver.flush();
  await Promise.resolve();
  await Promise.resolve();
  saver.schedule('last');
  const last = saver.flush();
  release();
  await Promise.all([first, last]);
  assert.deepEqual(writes, ['first', 'last']);
});

test('failed save blocks flush and retains the content for retry', async () => {
  let fail = true;
  const writes = [];
  const saver = createNoteSaver(async content => {
    if (fail) throw new Error('disk full');
    writes.push(content);
  }, assert.fail);
  saver.schedule('keep me');
  await assert.rejects(saver.flush(), /disk full/);
  fail = false;
  await saver.flush();
  assert.deepEqual(writes, ['keep me']);
});

test('confirmed note deletion cancels a pending autosave', async () => {
  const writes = [];
  const saver = createNoteSaver(async content => { writes.push(content); }, assert.fail);
  saver.schedule('deleted');
  await saver.cancel();
  await saver.flush();
  assert.deepEqual(writes, []);
});

test('failed deletion requeues pending edits for quit flush', async () => {
  const writes = [];
  const saver = createNoteSaver(async content => { writes.push(content); }, assert.fail);
  const content = 'unsaved edit';
  saver.schedule(content);
  await saver.cancel();
  try {
    await Promise.reject(new Error('permission denied'));
  } catch {
    saver.schedule(content);
  }
  await saver.flush();
  assert.deepEqual(writes, [content]);
});
