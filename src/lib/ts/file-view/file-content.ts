import { ZipReader, type ZipItem } from '../data-table/zip-reader';
import { readWordDocument, type WordBlock } from './word-document';

const MAX_SHOWN_CHARACTERS = 500_000;

export type FileContent =
	| { kind: 'word'; blocks: WordBlock[] }
	| { kind: 'archive'; items: ZipItem[] }
	| { kind: 'text'; text: string; isShortened: boolean }
	| { kind: 'unknown' };

export function isWordName(name: string) {
	return /[.](docx|docm|dotx)$/i.test(name);
}

export function isArchiveName(name: string) {
	return /[.]zip$/i.test(name);
}

function decodeText(bytes: Uint8Array): string | null {
	try {
		const text = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
		return text.includes(String.fromCharCode(0)) ? null : text;
	} catch {
		return null;
	}
}

export async function readFileContent(name: string, bytes: Uint8Array): Promise<FileContent> {
	if (isWordName(name)) return { kind: 'word', blocks: await readWordDocument(bytes) };
	if (isArchiveName(name)) return { kind: 'archive', items: new ZipReader(bytes).items() };
	const text = decodeText(bytes);
	if (text === null) return { kind: 'unknown' };
	return { kind: 'text', text: text.slice(0, MAX_SHOWN_CHARACTERS), isShortened: text.length > MAX_SHOWN_CHARACTERS };
}
