import assert from 'node:assert/strict';
import { test } from 'node:test';
import { pairPages } from './page-compare';

test('an added page does not mark the pages after it as changed', () => {
	assert.deepEqual(pairPages(['a', 'b'], ['a', 'new', 'b']), [
		{ before: 0, after: 0, changed: false },
		{ before: null, after: 1, changed: true },
		{ before: 1, after: 2, changed: false },
	]);
});

test('an edited page is shown next to its old version', () => {
	assert.deepEqual(pairPages(['a', 'b', 'c'], ['a', 'B', 'c'])[1], { before: 1, after: 1, changed: true });
});

test('a first version has only new pages', () => {
	assert.deepEqual(pairPages([], ['a']), [{ before: null, after: 0, changed: true }]);
});
