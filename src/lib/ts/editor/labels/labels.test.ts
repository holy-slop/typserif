import assert from 'node:assert/strict';
import { test } from 'node:test';
import { applyEdits, countUses, findDefinition, renameEdits, renameProblem } from './label-rename';
import { findLabels, labelAt } from './label-search';

const MAIN = `= Results <sec:results>
See @fig:one. and @smith2020[p. 3], or #cite(<smith2020>) and #ref(label("fig:one")).
#show <fig:one>: set text(red)
#figure(rect()) <fig:one>
// @fig:one in a comment
\`@fig:one\` and #import "@preview/cetz:0.3.0": canvas
`;
const BIB = `@article{smith2020,
	title = {One},
}
@inbook{jones, crossref = {smith2020} }
`;

const FILES = [
	{ path: 'main.typ', text: MAIN },
	{ path: 'refs.bib', text: BIB },
];

function keys(text: string, path: string) {
	return findLabels(text, path).map((use) => `${use.isDefinition ? "+" : ""}${use.key}`);
}

test('Typst labels and references are found outside code and comments', () => {
	const found = keys(MAIN, 'main.typ');
	assert.deepEqual(found, ['+sec:results', 'fig:one', 'smith2020', 'smith2020', 'fig:one', 'fig:one', '+fig:one']);
});

test('LaTeX lists of keys are split and links are left alone', () => {
	const text = '\\label{eq:a} \\eqref{eq:a} \\cite[p. 2]{one, two} \\href{https://x.org}{x} % \\ref{eq:a}';
	assert.deepEqual(keys(text, 'main.tex'), ['+eq:a', 'eq:a', 'one', 'two']);
});

test('the label under the cursor includes its marker', () => {
	assert.equal(labelAt('See @intro here', 'a.typ', 4)?.key, 'intro');
	assert.equal(labelAt('See @intro here', 'a.typ', 12), null);
});

test('a definition is found in another file', () => {
	assert.deepEqual(findDefinition(FILES, 'smith2020', 'main.typ'), { path: 'refs.bib', offset: BIB.indexOf('smith2020') });
	assert.equal(findDefinition(FILES, 'missing', 'main.typ'), null);
});

test('renaming changes every use in every file', () => {
	assert.deepEqual(countUses(FILES, 'smith2020'), { uses: 4, files: 2 });
	const renamed = renameEdits(FILES, 'smith2020', 'smith21').map((file) => applyEdits(file.before, file.edits));
	assert.equal(renamed[0], MAIN.replaceAll('smith2020', 'smith21'));
	assert.equal(renamed[1], BIB.replaceAll('smith2020', 'smith21'));
});

test('names that would break or clash are refused', () => {
	assert.ok(renameProblem(FILES, 'smith2020', 'two words'));
	assert.ok(renameProblem(FILES, 'smith2020', 'jones'));
	assert.ok(renameProblem(FILES, 'smith2020', 'ends.'));
	assert.equal(renameProblem(FILES, 'smith2020', 'smith:21'), null);
});
