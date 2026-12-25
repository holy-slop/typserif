import type { PdfStorage } from './pdf-storage';

const SIGNATURE = 'TYPSERIF-PDF';
const FORMAT_VERSION = 1;
const LINE_BREAK = 10;

export type PdfExportKind = 'pdf' | 'tys';

export interface ExportedFile {
	name: string;
	mimeType: string;
	bytes: Uint8Array<ArrayBuffer>;
}

export const isShareFile = (name: string) => /\.tys$/i.test(name);

const nameWithoutEnding = (name: string) => name.replace(/\.(pdf|tys)$/i, '');

export function packShareFile(pdf: Uint8Array, name: string): Uint8Array<ArrayBuffer> {
	const details = JSON.stringify({ version: FORMAT_VERSION, name: nameWithoutEnding(name) });
	const header = new TextEncoder().encode(`${SIGNATURE}\n${details}\n`);
	const packed = new Uint8Array(header.length + pdf.length);
	packed.set(header);
	packed.set(pdf, header.length);
	return packed;
}

export function pdfInShareFile(content: ArrayBuffer): ArrayBuffer {
	const bytes = new Uint8Array(content);
	const signatureEnd = bytes.indexOf(LINE_BREAK);
	const detailsEnd = bytes.indexOf(LINE_BREAK, signatureEnd + 1);
	const isValid = signatureEnd === SIGNATURE.length && detailsEnd > signatureEnd && new TextDecoder().decode(bytes.subarray(0, signatureEnd)) === SIGNATURE;
	if (!isValid) throw new Error('This is not a Typserif file, or it is damaged.');
	const details: { version?: number } = JSON.parse(new TextDecoder().decode(bytes.subarray(signatureEnd + 1, detailsEnd)));
	if ((details.version ?? 0) > FORMAT_VERSION) throw new Error('This file was made with a newer version of Typserif.');
	return content.slice(detailsEnd + 1);
}

export function storageFor(name: string, storage: PdfStorage): PdfStorage {
	if (!isShareFile(name)) return storage;
	return {
		currentVersion: storage.currentVersion,
		async load() {
			const { bytes, version } = await storage.load();
			return { bytes: pdfInShareFile(bytes), version };
		},
		save: (bytes, version) => storage.save(packShareFile(bytes, name), version)
	};
}

export function exportedFile(kind: PdfExportKind, name: string, pdf: Uint8Array<ArrayBuffer>): ExportedFile {
	const title = nameWithoutEnding(name);
	if (kind === 'tys') return { name: `${title}.tys`, mimeType: 'application/octet-stream', bytes: packShareFile(pdf, name) };
	return { name: `${title}_annotated.pdf`, mimeType: 'application/pdf', bytes: pdf };
}
