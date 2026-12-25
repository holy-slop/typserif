export interface StoredPdf {
	bytes: ArrayBuffer;
	version: string;
}

export interface PdfStorage {
	load(): Promise<StoredPdf>;
	currentVersion(): Promise<string>;
	save(bytes: Uint8Array<ArrayBuffer>, version: string): Promise<string>;
}

export class PdfConflictError extends Error {}
