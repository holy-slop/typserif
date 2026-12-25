const DELIMITERS = [',', ';', '\t'];

export function parseCsv(text: string, delimiter: string): string[][] {
	const rows: string[][] = [];
	let row: string[] = [];
	let cell = '';
	let quoted = false;

	function endRow() {
		row.push(cell);
		if (row.length > 1 || row[0] !== '') rows.push(row);
		row = [];
		cell = '';
	}

	for (let index = 0; index < text.length; index++) {
		const character = text[index];
		if (quoted) {
			if (character !== '"') cell += character;
			else if (text[index + 1] === '"') {
				cell += '"';
				index++;
			} else quoted = false;
		} else if (character === '"' && cell === '') quoted = true;
		else if (character === delimiter) {
			row.push(cell);
			cell = '';
		} else if (character === '\n' || character === '\r') {
			if (character === '\r' && text[index + 1] === '\n') index++;
			endRow();
		} else cell += character;
	}
	if (cell !== '' || row.length > 0) endRow();
	return rows;
}

export function detectDelimiter(text: string): string {
	const firstLines = text.split(/\r?\n/, 10).join('\n');
	const columnCounts = DELIMITERS.map((delimiter) => parseCsv(firstLines, delimiter)[0]?.length ?? 0);
	return DELIMITERS[columnCounts.indexOf(Math.max(...columnCounts))];
}

export function padRows(rows: string[][]): string[][] {
	const columnCount = rows.reduce((widest, row) => Math.max(widest, row.length), 0);
	return rows.map((row) => [...row, ...Array<string>(columnCount - row.length).fill('')]);
}

function csvCell(cell: string) {
	return /[",\r\n]/.test(cell) ? `"${cell.replace(/"/g, '""')}"` : cell;
}

export function formatCsv(rows: string[][]): string {
	return rows.map((row) => (row.length === 1 && row[0] === '' ? '""' : row.map(csvCell).join(','))).join('\n') + '\n';
}
