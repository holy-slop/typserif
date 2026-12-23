import assert from 'node:assert/strict';
import { test } from 'node:test';
import { buildFigureGrid, defaultZoom, zoomFromDrag } from './figure-grid';
import { buildNotationTable, findSymbols } from './notation';

const CELLS = [
	{ imageCode: '#image("a.png", width: 100%)', note: 'Input' },
	{ imageCode: '#image("b.png", width: 100%)', note: '' },
];

function codes(text: string, syntax: 'typst' | 'latex') {
	return findSymbols([text], syntax).map((symbol) => symbol.code);
}

test('every image in a grid uses the same zoom settings', () => {
	const code = buildFigureGrid({ syntax: 'typst', cells: CELLS, columns: 2, caption: 'Results', label: 'fig: results', zoom: defaultZoom }, '');
	assert.equal(code.match(/\.\.zoom-area/g)?.length, 2);
	assert.equal(code.match(/#let zoom-area/g)?.length, 1);
	assert.ok(code.includes('(a) Input'));
	assert.ok(code.endsWith(') <fig:-results>'));
});

test('the zoom helper is only added once', () => {
	const grid = { syntax: 'typst' as const, cells: CELLS, columns: 2, caption: '', label: '', zoom: defaultZoom };
	const first = buildFigureGrid(grid, '');
	assert.ok(first.includes('#let zoom-view('));
	assert.ok(!buildFigureGrid(grid, first).includes('#let zoom-view('));
});

test('LaTeX grids start a new row after the last column', () => {
	const cells = [1, 2, 3].map((number) => ({ imageCode: `\\includegraphics{${number}}`, note: '' }));
	const code = buildFigureGrid({ syntax: 'latex', cells, columns: 2, caption: '', label: '', zoom: null }, '');
	assert.equal(code.match(/\[1ex\]/g)?.length, 1);
	assert.equal(code.match(/\\begin\{minipage\}/g)?.length, 3);
});

test('a zoom area stays square and inside the image', () => {
	assert.deepEqual(zoomFromDrag({ x: 100, y: 50 }, { x: 60, y: 90 }, { width: 200, height: 100 }), { x: 30, y: 50, size: 20 });
	assert.deepEqual(zoomFromDrag({ x: 180, y: 0 }, { x: 400, y: 80 }, { width: 200, height: 100 }), { x: 90, y: 0, size: 10 });
});

test('Typst symbols leave out functions, indices and text', () => {
	assert.deepEqual(codes('$sin(x_i) + bold(W) dot alpha_0$ and $T_"max"$ `$q$`', 'typst'), ['x', 'bold(W)', 'alpha_0', 'T_"max"']);
});

test('LaTeX symbols leave out commands', () => {
	assert.deepEqual(codes('$\\frac{x_i}{\\sigma} + \\mathbf{W}$ and \\(T_{\\text{max}}\\) costs \\$5', 'latex'), ['x', '\\sigma', '\\mathbf{W}', 'T_{\\text{max}}']);
});

test('a meaning is read from the sentence around a symbol', () => {
	const [symbol] = findSymbols(['where $eta$ is the learning rate, and more'], 'typst');
	assert.equal(symbol.meaning, 'learning rate');
	assert.ok(buildNotationTable([symbol], 'typst', '').includes('[$eta$], [Learning rate],'));
});
