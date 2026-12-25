import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { markAtPoint, markBounds, moveMark, type Mark } from './marks';
import { noteCardTops } from './note-layout';
import { packShareFile, pdfInShareFile } from './share-file';
import { parseMark } from './parse-mark';
import { textBoxesBetween, textRun } from './text-runs';

const line: Mark = { id: 'a', page: 1, color: '#112233', kind: 'line', width: 2, start: { x: 0, y: 0 }, end: { x: 100, y: 0 } };

describe('PDF marks', () => {
	test('finds a line near the pointer on its own page', () => {
		assert.equal(markAtPoint([line], 1, { x: 50, y: 4 })?.id, 'a');
		assert.equal(markAtPoint([line], 1, { x: 50, y: 40 }), null);
		assert.equal(markAtPoint([line], 2, { x: 50, y: 4 }), null);
	});

	test('moves with its bounds', () => {
		assert.deepEqual(markBounds(moveMark(line, { x: 10, y: 5 })), { x: 9, y: 4, width: 102, height: 2 });
	});

	test('refuses unknown or unsafe data', () => {
		assert.deepEqual(parseMark(JSON.parse(JSON.stringify(line))), line);
		assert.equal(parseMark({ ...line, color: 'red;}' }), null);
		assert.equal(parseMark({ ...line, end: null }), null);
		assert.equal(parseMark({ ...line, kind: 'other' }), null);
	});
});

describe('text between two points', () => {
	const runs = [textRun([10, 0, 0, -10, 0, 20], 100), textRun([10, 0, 0, -10, 0, 40], 100)];

	test('covers part of one line', () => {
		assert.deepEqual(textBoxesBetween(runs, { x: 60, y: 18 }, { x: 20, y: 18 }), [{ x: 20, y: 12, width: 40, height: 10 }]);
	});

	test('covers the end of one line and the start of the next', () => {
		const boxes = textBoxesBetween(runs, { x: 60, y: 18 }, { x: 30, y: 38 });
		assert.deepEqual(boxes.map(({ x, width }) => [x, width]), [[60, 40], [0, 30]]);
	});

	test('finds nothing far away from text', () => {
		assert.deepEqual(textBoxesBetween(runs, { x: 50, y: 300 }, { x: 80, y: 320 }), []);
	});
});

test('note cards do not overlap and stay on the page', () => {
	assert.deepEqual(noteCardTops([{ top: 100, height: 50 }, { top: 110, height: 50 }], 500), [100, 158]);
	assert.deepEqual(noteCardTops([{ top: 460, height: 50 }, { top: 480, height: 50 }], 500), [392, 450]);
});

test('a share file gives back the same PDF', () => {
	const pdf = new TextEncoder().encode('%PDF-1.7\nbody\n');
	assert.deepEqual(new Uint8Array(pdfInShareFile(packShareFile(pdf, 'Report.pdf').buffer)), pdf);
	assert.throws(() => pdfInShareFile(new Uint8Array(pdf).buffer));
});
