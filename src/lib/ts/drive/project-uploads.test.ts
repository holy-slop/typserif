import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { conflictingUploads, keepBothName, uploadPath } from './project-uploads';

describe('project uploads', () => {
	test('upload paths join the folder and the file name', () => {
		assert.equal(uploadPath('', 'fig.png'), 'fig.png');
		assert.equal(uploadPath('images', 'fig.png'), 'images/fig.png');
	});

	test('only names that already exist in the target folder conflict', () => {
		const existing = ['main.typ', 'images/fig.png', 'fig.png'];
		assert.deepEqual(conflictingUploads(['fig.png', 'new.png'], 'images', existing), ['fig.png']);
		assert.deepEqual(conflictingUploads(['main.typ', 'fig.png', 'other.typ'], '', existing), ['main.typ', 'fig.png']);
		assert.deepEqual(conflictingUploads(['MAIN.typ'], '', existing), []);
	});

	test('ZIP archives never conflict, because they are unpacked', () => {
		assert.deepEqual(conflictingUploads(['assets.zip'], '', ['assets.zip']), []);
	});

	test('keeping both numbers the new copy before its extension', () => {
		const taken = new Set(['fig.png', 'fig (1).png', 'images/notes']);
		assert.equal(keepBothName('fig.png', '', taken), 'fig (2).png');
		assert.equal(keepBothName('notes', 'images', taken), 'notes (1)');
		assert.equal(keepBothName('.latexmkrc', '', new Set(['.latexmkrc'])), '.latexmkrc (1)');
		assert.equal(keepBothName('archive.tar.gz', '', new Set(['archive.tar.gz'])), 'archive.tar (1).gz');
	});
});
