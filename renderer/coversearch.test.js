'use strict';
const test = require('node:test');
const assert = require('node:assert');
const { pickReleases } = require('./coversearch.js');

test('cover search shows each album once, in the order found', () => {
  const r = (id, releaseGroupId) => ({ id, releaseGroupId });
  const ids = (list, max) => pickReleases(list, max).map((x) => x.id);
  assert.deepStrictEqual(ids([r('a', 'g1'), r('b', 'g2'), r('c', 'g1')]), ['a', 'b']);
  // Discogs: no master is '0' or empty, and those are different albums
  assert.deepStrictEqual(ids([r('1', '0'), r('2', '0'), r('3', '')]), ['1', '2', '3']);
  assert.deepStrictEqual(ids([r('a', 'g1'), r('b', 'g2'), r('c', 'g3')], 2), ['a', 'b']);
});
