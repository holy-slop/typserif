import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { boxBetween, edgeScrollSpeed, keysInBox, movedFarEnough } from './selection-box';

const items = [
	{ key: 'folder:a', box: { left: 0, top: 0, right: 100, bottom: 40 } },
	{ key: 'document:b', box: { left: 120, top: 0, right: 220, bottom: 40 } },
	{ key: 'file:c', box: { left: 0, top: 60, right: 100, bottom: 100 } }
];

describe('drive selection box', () => {
	test('selects the same items in every drag direction', () => {
		const start = { x: 110, y: 50 };
		assert.deepEqual(keysInBox(items, boxBetween(start, { x: 130, y: 10 })), ['document:b']);
		assert.deepEqual(keysInBox(items, boxBetween({ x: 130, y: 10 }, start)), ['document:b']);
		assert.deepEqual(keysInBox(items, boxBetween(start, { x: 50, y: 80 })), ['file:c']);
	});

	test('selects every item the box touches', () => {
		assert.deepEqual(keysInBox(items, boxBetween({ x: 50, y: 20 }, { x: 150, y: 70 })), ['folder:a', 'document:b', 'file:c']);
		assert.deepEqual(keysInBox(items, boxBetween({ x: 105, y: 45 }, { x: 115, y: 55 })), []);
	});

	test('ignores small movements', () => {
		assert.equal(movedFarEnough({ x: 0, y: 0 }, { x: 2, y: 2 }, 5), false);
		assert.equal(movedFarEnough({ x: 0, y: 0 }, { x: 3, y: 4 }, 5), true);
	});

	test('scrolls faster closer to the edges', () => {
		assert.equal(edgeScrollSpeed(300, 100, 500, 40, 16), 0);
		assert.equal(edgeScrollSpeed(120, 100, 500, 40, 16), -8);
		assert.equal(edgeScrollSpeed(480, 100, 500, 40, 16), 8);
		assert.equal(edgeScrollSpeed(900, 100, 500, 40, 16), 16);
	});
});
