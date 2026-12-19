import { test } from 'node:test';
import assert from 'node:assert/strict';
import { loadCollapsedFolders, movedFolders, saveCollapsedFolders } from './collapsed-folders';

function memoryStorage() {
	const items = new Map<string, string>();
	return {
		items,
		getItem: (name: string) => items.get(name) ?? null,
		setItem: (name: string, value: string) => void items.set(name, value),
		removeItem: (name: string) => void items.delete(name)
	};
}

test('collapsed folders come back for the same project only', () => {
	const storage = memoryStorage();
	saveCollapsedFolders('a', new Set(['figures', 'chapters/old']), ['figures', 'chapters', 'chapters/old'], storage);
	assert.deepEqual([...loadCollapsedFolders('a', storage)], ['chapters/old', 'figures']);
	assert.deepEqual([...loadCollapsedFolders('b', storage)], []);
});

test('folders that no longer exist are dropped and an empty set clears the entry', () => {
	const storage = memoryStorage();
	saveCollapsedFolders('a', new Set(['gone', 'figures']), ['figures'], storage);
	assert.deepEqual([...loadCollapsedFolders('a', storage)], ['figures']);
	saveCollapsedFolders('a', new Set(['gone']), ['figures'], storage);
	assert.equal(storage.items.size, 0);
});

test('broken or missing storage gives an empty set', () => {
	const storage = memoryStorage();
	storage.items.set('project-collapsed-folders:a', '{not json');
	assert.deepEqual([...loadCollapsedFolders('a', storage)], []);
	storage.items.set('project-collapsed-folders:a', '{"figures":true}');
	assert.deepEqual([...loadCollapsedFolders('a', storage)], []);
	assert.deepEqual([...loadCollapsedFolders('a', undefined)], []);
});

test('moving a folder carries its subfolders along', () => {
	assert.deepEqual(movedFolders(['a', 'a/b', 'ab', 'c/a'], 'a', 'x/a'), ['x/a', 'x/a/b', 'ab', 'c/a']);
});
