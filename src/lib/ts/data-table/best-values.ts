export type BestValue = 'highest' | 'lowest';

const LEADING_NUMBER = /^\s*[^\d\s+−.-]?\s*([+−-]?\d*\.?\d+(?:[eE][+-]?\d+)?)/;
const WHOLE_NUMBER_CELL = /^\s*[^\d\s\p{L}+−.-]?\s*[+−-]?[\d.,]*\d(?:[eE][+-]?\d+)?\s*(?:%|±.*|\(.*\))?\s*$/u;

export function numberIn(cell: string, delimiter: string): number | null {
	const plain = delimiter === ';' ? cell.replaceAll(',', '.') : cell.replaceAll(',', '');
	const match = plain.match(LEADING_NUMBER);
	return match ? Number(match[1].replace('−', '-')) : null;
}

export function isNumberColumn(rows: string[][], column: number): boolean {
	const filled = rows.map((row) => row[column] ?? '').filter((cell) => cell.trim() !== '');
	return filled.length > 0 && filled.every((cell) => WHOLE_NUMBER_CELL.test(cell));
}

export function bestInColumn(rows: string[][], column: number, best: BestValue, delimiter: string): number | null {
	const numbers = rows.map((row) => numberIn(row[column] ?? '', delimiter)).filter((value) => value !== null);
	if (numbers.length === 0) return null;
	return numbers.reduce((winner, value) => (best === 'highest' ? Math.max(winner, value) : Math.min(winner, value)));
}
