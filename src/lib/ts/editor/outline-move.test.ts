import assert from 'node:assert/strict';
import { test } from 'node:test';
import { parseOutline } from './outline';
import { canMoveSection, moveSection, siblingDestination } from './outline-move';

const TEXT = 'Intro\n\n= One\nfirst\n\n== Inside\ndetail\n\n= Two\nsecond\n\n= Three\nthird\n';

function moved(title: string, before: string | null, text = TEXT) {
	const entries = parseOutline(text, 'main.typ');
	const index = entries.findIndex((entry) => entry.title === title);
	const destination = entries.find((entry) => entry.title === before)?.offset ?? text.length;
	const move = moveSection(text, entries, index, destination);
	if (!move) return null;
	const result = [...move.changes].reverse().reduce((current, change) => current.slice(0, change.from) + change.insert + current.slice(change.to), text);
	assert.ok(result.slice(move.headingOffset).startsWith('='));
	assert.ok(result.slice(move.headingOffset).includes(title));
	return result;
}

test('a section moves with its subsections', () => {
	assert.equal(moved('One', 'Three'), 'Intro\n\n= Two\nsecond\n\n= One\nfirst\n\n== Inside\ndetail\n\n= Three\nthird\n');
});

test('the last section keeps the blank lines when it moves up', () => {
	assert.equal(moved('Three', 'One'), 'Intro\n\n= Three\nthird\n\n= One\nfirst\n\n== Inside\ndetail\n\n= Two\nsecond\n');
});

test('a section moved to the end keeps the end of the file', () => {
	assert.equal(moved('Two', null), 'Intro\n\n= One\nfirst\n\n== Inside\ndetail\n\n= Three\nthird\n\n= Two\nsecond\n');
});

test('a file without a last line break still separates sections', () => {
	assert.equal(moved('B', 'A', '= A\none\n= B\ntwo'), '= B\ntwo\n= A\none');
	assert.equal(moved('A', null, '= A\none\n= B\ntwo'), '= B\ntwo\n= A\none');
});

test('a section cannot move into itself or to where it already is', () => {
	const entries = parseOutline(TEXT, 'main.typ');
	assert.equal(canMoveSection(TEXT, entries, 0, entries[0].offset), false);
	assert.equal(canMoveSection(TEXT, entries, 0, entries[1].offset), false);
	assert.equal(canMoveSection(TEXT, entries, 0, entries[2].offset), false);
	assert.equal(canMoveSection(TEXT, entries, 0, entries[3].offset), true);
});

test('a section can swap places with the ones beside it', () => {
	const entries = parseOutline(TEXT, 'main.typ');
	assert.equal(siblingDestination(TEXT, entries, 2, 'up'), entries[0].offset);
	assert.equal(siblingDestination(TEXT, entries, 0, 'down'), entries[3].offset);
	assert.equal(siblingDestination(TEXT, entries, 1, 'down'), null);
	assert.equal(siblingDestination(TEXT, entries, 0, 'up'), null);
	assert.equal(siblingDestination(TEXT, entries, 2, 'down'), TEXT.length);
});
