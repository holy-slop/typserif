import { detectDelimiter, padRows, parseCsv } from './csv';
import { readWorkbook } from './workbook';

export interface DataSheet {
	name: string;
	rows: string[][];
}

export interface DataFile {
	sheets: DataSheet[];
	delimiter: string;
	hasEvenRows: boolean;
}

export const DATA_FILE_ENDINGS = ['csv', 'tsv', 'xlsx', 'xlsm'];

export function isExcelName(name: string) {
	return /\.(xlsx|xlsm)$/i.test(name);
}

export function isDataName(name: string) {
	return /\.(csv|tsv|xlsx|xlsm)$/i.test(name);
}

function decodeText(bytes: Uint8Array) {
	try {
		return new TextDecoder('utf-8', { fatal: true }).decode(bytes);
	} catch {
		throw new Error('This file is not saved as UTF-8 text. In Excel, save it as "CSV UTF-8".');
	}
}

export async function readDataFile(name: string, bytes: Uint8Array): Promise<DataFile> {
	if (isExcelName(name)) return { sheets: await readWorkbook(bytes), delimiter: ',', hasEvenRows: true };
	const text = decodeText(bytes);
	const delimiter = /\.tsv$/i.test(name) ? '\t' : detectDelimiter(text);
	const rows = parseCsv(text, delimiter);
	const hasEvenRows = rows.every((row) => row.length === rows[0].length);
	return { sheets: [{ name, rows: padRows(rows) }], delimiter, hasEvenRows };
}
