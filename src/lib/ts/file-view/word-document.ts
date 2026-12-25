import { ZipReader } from '../data-table/zip-reader';

export interface WordRun {
	text: string;
	bold: boolean;
	italic: boolean;
}

export interface WordParagraph {
	kind: 'paragraph';
	headingLevel: number;
	isListItem: boolean;
	runs: WordRun[];
}

export interface WordTable {
	kind: 'table';
	rows: string[][];
}

export type WordBlock = WordParagraph | WordTable;

const OFF_VALUES = ['0', 'false', 'off'];

function parseXml(text: string): Document {
	return new DOMParser().parseFromString(text, 'application/xml');
}

function childrenNamed(parent: Element | undefined, name: string): Element[] {
	return parent ? [...parent.children].filter((child) => child.localName === name) : [];
}

function valueOf(element: Element | undefined): string {
	return element ? ([...element.attributes].find((attribute) => attribute.localName === 'val')?.value ?? '') : '';
}

function isOn(properties: Element | undefined, name: string): boolean {
	const setting = childrenNamed(properties, name)[0];
	return setting !== undefined && !OFF_VALUES.includes(valueOf(setting));
}

function readStyleNames(text: string | null): Map<string, string> {
	const names = new Map<string, string>();
	if (text === null) return names;
	for (const style of parseXml(text).getElementsByTagNameNS('*', 'style')) {
		const id = [...style.attributes].find((attribute) => attribute.localName === 'styleId')?.value;
		if (id) names.set(id, valueOf(childrenNamed(style, 'name')[0]).toLowerCase());
	}
	return names;
}

function headingLevelOf(styleName: string): number {
	if (styleName === 'title') return 1;
	const level = Number(styleName.match(/^heading ([1-9])$/)?.[1] ?? 0);
	return Math.min(level, 6);
}

function runText(run: Element): string {
	return [...run.children]
		.map((part) => {
			if (part.localName === 't') return part.textContent ?? '';
			if (part.localName === 'tab') return String.fromCharCode(9);
			return part.localName === 'br' || part.localName === 'cr' ? String.fromCharCode(10) : '';
		})
		.join('');
}

function readRuns(paragraph: Element): WordRun[] {
	return [...paragraph.getElementsByTagNameNS('*', 'r')]
		.filter((run) => !run.closest('Fallback'))
		.map((run) => {
			const properties = childrenNamed(run, 'rPr')[0];
			return { text: runText(run), bold: isOn(properties, 'b'), italic: isOn(properties, 'i') };
		})
		.filter((run) => run.text !== '');
}

function readParagraph(paragraph: Element, styleNames: Map<string, string>): WordParagraph {
	const properties = childrenNamed(paragraph, 'pPr')[0];
	const styleId = valueOf(childrenNamed(properties, 'pStyle')[0]);
	const styleName = styleNames.get(styleId) ?? '';
	return {
		kind: 'paragraph',
		headingLevel: headingLevelOf(styleName),
		isListItem: childrenNamed(properties, 'numPr').length > 0 || styleName.startsWith('list '),
		runs: readRuns(paragraph)
	};
}

function cellText(cell: Element): string {
	return [...cell.getElementsByTagNameNS('*', 'p')]
		.map((paragraph) => readRuns(paragraph).map((run) => run.text).join(''))
		.join(String.fromCharCode(10));
}

function readTable(table: Element): WordTable {
	const rows = childrenNamed(table, 'tr').map((row) => childrenNamed(row, 'tc').map(cellText));
	return { kind: 'table', rows };
}

function readBlocks(parent: Element | undefined, styleNames: Map<string, string>): WordBlock[] {
	return [...(parent?.children ?? [])].flatMap((element): WordBlock[] => {
		if (element.localName === 'p') return [readParagraph(element, styleNames)];
		if (element.localName === 'tbl') return [readTable(element)];
		if (element.localName === 'sdt') return readBlocks(childrenNamed(element, 'sdtContent')[0], styleNames);
		return [];
	});
}

export async function readWordDocument(bytes: Uint8Array): Promise<WordBlock[]> {
	const archive = new ZipReader(bytes);
	const text = await archive.readText('word/document.xml');
	if (text === null) throw new Error('This is not a readable Word file.');
	const styleNames = readStyleNames(await archive.readText('word/styles.xml'));
	return readBlocks(parseXml(text).getElementsByTagNameNS('*', 'body')[0], styleNames);
}
