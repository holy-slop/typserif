import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { gzipSync } from 'node:zlib';
import { MessageReader } from './message-reader';

function packed(text: string): ArrayBuffer {
	return new Uint8Array(gzipSync(text)).buffer;
}

describe('MessageReader', () => {
	test('reads plain text at once', () => {
		const received: string[] = [];
		new MessageReader((text) => received.push(text)).add('first');
		assert.deepEqual(received, ['first']);
	});

	test('keeps the order of compressed and plain messages', async () => {
		const received: string[] = [];
		const reader = new MessageReader((text) => received.push(text));
		reader.add(packed('first'.repeat(10000)));
		reader.add('second');
		await reader.add(packed('third'));
		assert.deepEqual(received, ['first'.repeat(10000), 'second', 'third']);
	});

	test('continues after a damaged message', async () => {
		const received: string[] = [];
		const reader = new MessageReader((text) => received.push(text));
		reader.add(new Uint8Array([1, 2, 3]).buffer);
		await reader.add('next');
		assert.deepEqual(received, ['next']);
	});
});
