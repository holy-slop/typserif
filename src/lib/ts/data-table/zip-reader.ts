const END_SIGNATURE = 0x06054b50;
const ENTRY_SIGNATURE = 0x02014b50;
const END_LENGTH = 22;
const MAX_COMMENT_LENGTH = 0xffff;
const STORED = 0;
const DEFLATED = 8;
const MAX_ENTRY_BYTES = 200 * 1024 * 1024;

export interface ZipItem {
	name: string;
	size: number;
}

interface ZipEntry {
	size: number;
	method: number;
	compressedSize: number;
	headerOffset: number;
}

function findEnd(view: DataView) {
	const lowest = Math.max(0, view.byteLength - END_LENGTH - MAX_COMMENT_LENGTH);
	for (let offset = view.byteLength - END_LENGTH; offset >= lowest; offset--) {
		if (view.getUint32(offset, true) === END_SIGNATURE) return offset;
	}
	throw new Error('This file could not be read. It may be damaged or protected with a password.');
}

async function inflate(data: Uint8Array<ArrayBuffer>): Promise<Uint8Array> {
	const reader = new Blob([data]).stream().pipeThrough(new DecompressionStream('deflate-raw')).getReader();
	const chunks: Uint8Array<ArrayBuffer>[] = [];
	let size = 0;
	for (let part = await reader.read(); !part.done; part = await reader.read()) {
		size += part.value.length;
		if (size > MAX_ENTRY_BYTES) {
			await reader.cancel();
			throw new Error('This file is too large to read.');
		}
		chunks.push(new Uint8Array(part.value));
	}
	return new Uint8Array(await new Blob(chunks).arrayBuffer());
}

export class ZipReader {
	private readonly bytes: Uint8Array<ArrayBuffer>;
	private readonly view: DataView;
	private readonly entries = new Map<string, ZipEntry>();

	constructor(source: Uint8Array) {
		this.bytes = new Uint8Array(source);
		this.view = new DataView(this.bytes.buffer);
		const end = findEnd(this.view);
		const count = this.view.getUint16(end + 10, true);
		let offset = this.view.getUint32(end + 16, true);
		const decoder = new TextDecoder();
		for (let index = 0; index < count && this.view.getUint32(offset, true) === ENTRY_SIGNATURE; index++) {
			const nameLength = this.view.getUint16(offset + 28, true);
			this.entries.set(decoder.decode(this.bytes.subarray(offset + 46, offset + 46 + nameLength)), {
				method: this.view.getUint16(offset + 10, true),
				size: this.view.getUint32(offset + 24, true),
				compressedSize: this.view.getUint32(offset + 20, true),
				headerOffset: this.view.getUint32(offset + 42, true)
			});
			offset += 46 + nameLength + this.view.getUint16(offset + 30, true) + this.view.getUint16(offset + 32, true);
		}
	}

	items(): ZipItem[] {
		return [...this.entries].map(([name, entry]) => ({ name, size: entry.size }));
	}

	async readText(name: string): Promise<string | null> {
		const entry = this.entries.get(name);
		if (!entry) return null;
		const nameLength = this.view.getUint16(entry.headerOffset + 26, true);
		const extraLength = this.view.getUint16(entry.headerOffset + 28, true);
		const start = entry.headerOffset + 30 + nameLength + extraLength;
		const data = this.bytes.slice(start, start + entry.compressedSize);
		if (entry.method !== STORED && entry.method !== DEFLATED) throw new Error('This file is packed in a way that cannot be read.');
		return new TextDecoder().decode(entry.method === STORED ? data : await inflate(data));
	}
}
