import { builtInFormat, formatNumber } from './cell-format';
import { padRows } from './csv';
import type { DataSheet } from './data-file';
import { ZipReader } from './zip-reader';

const MAX_ROWS = 100_000;
const MAX_COLUMNS = 1000;

interface WorkbookStyles {
	sharedTexts: string[];
	cellFormats: string[];
	startsIn1904: boolean;
}

function parseXml(text: string | null): Document | null {
	return text === null ? null : new DOMParser().parseFromString(text, 'application/xml');
}

function elements(parent: Document | Element | null | undefined, name: string): Element[] {
	return parent ? [...parent.getElementsByTagNameNS('*', name)] : [];
}

function textOf(parent: Element): string {
	return elements(parent, 't')
		.filter((part) => part.parentElement?.localName !== 'rPh')
		.map((part) => part.textContent ?? '')
		.join('');
}

function readCellFormats(styles: Document | null): string[] {
	const customFormats = new Map(elements(styles, 'numFmt').map((format) => [Number(format.getAttribute('numFmtId')), format.getAttribute('formatCode') ?? '']));
	return elements(elements(styles, 'cellXfs')[0], 'xf').map((style) => {
		const id = Number(style.getAttribute('numFmtId') ?? 0);
		return customFormats.get(id) ?? builtInFormat(id);
	});
}

function cellPosition(reference: string | null): { column: number; row: number } | null {
	const match = reference?.match(/^([A-Z]+)(\d+)$/);
	if (!match) return null;
	const column = [...match[1]].reduce((total, letter) => total * 26 + letter.charCodeAt(0) - 64, 0) - 1;
	return { column, row: Number(match[2]) - 1 };
}

function cellText(cell: Element, { sharedTexts, cellFormats, startsIn1904 }: WorkbookStyles): string {
	const type = cell.getAttribute('t');
	if (type === 'inlineStr') return textOf(cell);
	const value = elements(cell, 'v')[0]?.textContent ?? '';
	if (type === 's') return sharedTexts[Number(value)] ?? '';
	if (type === 'b') return value === '1' ? 'TRUE' : 'FALSE';
	if (type && type !== 'n') return value;
	return formatNumber(value, cellFormats[Number(cell.getAttribute('s') ?? 0)] ?? '', startsIn1904);
}

function withoutEmptyEdges(rows: string[][]): string[][] {
	const isFilled = (row: string[] | undefined) => !!row?.some((cell) => cell !== '');
	const filledRows = rows.filter(isFilled);
	const usedColumns = filledRows[0]?.map((_, column) => filledRows.some((row) => row[column] !== '')) ?? [];
	const first = usedColumns.indexOf(true);
	const last = usedColumns.lastIndexOf(true);
	return filledRows.map((row) => row.slice(first, last + 1));
}

function readSheetRows(sheet: Document | null, styles: WorkbookStyles): string[][] {
	const rows: string[][] = [];
	elements(sheet, 'row').forEach((rowElement, rowIndex) => {
		if (rowIndex >= MAX_ROWS) return;
		const row: string[] = [];
		elements(rowElement, 'c').forEach((cell, cellIndex) => {
			const column = cellPosition(cell.getAttribute('r'))?.column ?? cellIndex;
			if (column >= MAX_COLUMNS) return;
			while (row.length < column) row.push('');
			row[column] = cellText(cell, styles);
		});
		rows.push(row);
	});
	return withoutEmptyEdges(padRows(rows));
}

function targetPath(target: string) {
	return target.startsWith('/') ? target.slice(1) : `xl/${target}`;
}

export async function readWorkbook(bytes: Uint8Array): Promise<DataSheet[]> {
	const zip = new ZipReader(bytes);
	const [workbook, links, texts, styleSheet] = await Promise.all(
		['xl/workbook.xml', 'xl/_rels/workbook.xml.rels', 'xl/sharedStrings.xml', 'xl/styles.xml'].map(async (name) => parseXml(await zip.readText(name)))
	);
	if (!workbook) throw new Error('This is not a readable Excel file.');

	const targets = new Map(elements(links, 'Relationship').map((link) => [link.getAttribute('Id'), link.getAttribute('Target') ?? '']));
	const styles: WorkbookStyles = {
		sharedTexts: elements(texts, 'si').map(textOf),
		cellFormats: readCellFormats(styleSheet),
		startsIn1904: ['1', 'true'].includes(elements(workbook, 'workbookPr')[0]?.getAttribute('date1904') ?? '')
	};

	const sheets: DataSheet[] = [];
	for (const sheet of elements(workbook, 'sheet')) {
		const linkId = [...sheet.attributes].find((attribute) => attribute.localName === 'id' && attribute.prefix)?.value ?? null;
		const target = targets.get(linkId);
		if (!target?.includes('worksheets/')) continue;
		const rows = readSheetRows(parseXml(await zip.readText(targetPath(target))), styles);
		sheets.push({ name: sheet.getAttribute('name') ?? `Sheet ${sheets.length + 1}`, rows });
	}
	return sheets;
}
