import { escapeLatexText, typstFigure } from '../editor/captions';
import { bestInColumn, isNumberColumn, numberIn, type BestValue } from './best-values';

export interface TableChoices {
	path: string;
	rows: string[][];
	delimiter: string;
	hasHeader: boolean;
	columns: number[];
	best: Map<number, BestValue>;
	caption: string;
}

const NUMBER_PATTERN = '^\\s*[^\\d\\s+−.-]?\\s*([+−-]?\\d*\\.?\\d+(?:[eE][+-]?\\d+)?)';

function typstString(text: string) {
	return `"${text.replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/\t/g, '\\t')}"`;
}

function typstList(items: (string | number)[]) {
	return items.length === 1 ? `(${items[0]},)` : `(${items.join(', ')})`;
}

function bodyRows({ rows, hasHeader }: TableChoices) {
	return hasHeader ? rows.slice(1) : rows;
}

function readRowsCode({ path, delimiter, columns, rows }: TableChoices) {
	const file = `csv(${typstString(path)}${delimiter === ',' ? '' : `, delimiter: ${typstString(delimiter)}`})`;
	const usesEveryColumn = columns.length === rows[0].length;
	return usesEveryColumn ? file : `${file}.map(row => ${typstList(columns)}.map(column => row.at(column)))`;
}

function bestValueCode({ columns, best, delimiter }: TableChoices): string[] {
	const picks = columns.flatMap((column, position) => {
		const choice = best.get(column);
		return choice ? [`"${position}": ${choice === 'highest' ? 'calc.max' : 'calc.min'}`] : [];
	});
	return [
		'  let number(cell) = {',
		`    let found = cell.replace(",", "${delimiter === ';' ? '.' : ''}").match(regex("${NUMBER_PATTERN}"))`,
		'    if found != none { float(found.captures.first().replace("−", "-")) }',
		'  }',
		`  let best = (${picks.join(', ')}).pairs().map(((column, pick)) => {`,
		'    let values = body.map(row => number(row.at(int(column)))).filter(value => value != none)',
		'    (column, if values.len() > 0 { pick(..values) })',
		'  }).to-dict()',
		'  let show-cell(column, cell) = {',
		'    let winner = best.at(str(column), default: none)',
		'    if winner != none and number(cell) == winner { strong(cell) } else { cell }',
		'  }'
	];
}

export function typstDataTable(choices: TableChoices): string {
	const { columns, hasHeader, caption } = choices;
	const marksBest = columns.some((column) => choices.best.has(column));
	const alignments = columns.map((column) => (isNumberColumn(bodyRows(choices), column) ? 'right' : 'left'));
	const cells = marksBest ? 'body.map(row => row.enumerate().map(((column, cell)) => show-cell(column, cell))).flatten()' : 'body.flatten()';
	const code = [
		'#{',
		`  let rows = ${readRowsCode(choices)}`,
		`  let body = ${hasHeader ? 'rows.slice(1)' : 'rows'}`,
		...(marksBest ? bestValueCode(choices) : []),
		'  table(',
		`    columns: ${columns.length},`,
		`    align: ${typstList(alignments)},`,
		...(hasHeader ? ['    table.header(..rows.first().map(strong)),'] : []),
		`    ..${cells},`,
		'  )',
		'}'
	].join('\n');
	return caption ? typstFigure(code, caption) : code;
}

export function latexDataTable(choices: TableChoices): string {
	const { rows, columns, best, delimiter, hasHeader, caption } = choices;
	const body = bodyRows(choices);
	const winners = new Map([...best].map(([column, choice]) => [column, bestInColumn(body, column, choice, delimiter)]));
	const line = (cells: string[]) => `  ${cells.join(' & ')} \\\\`;
	const bold = (text: string) => `\\textbf{${text}}`;

	function bodyCell(row: string[], column: number) {
		const text = escapeLatexText(row[column]);
		const winner = winners.get(column) ?? null;
		return winner !== null && numberIn(row[column], delimiter) === winner ? bold(text) : text;
	}

	const table = [
		`\\begin{tabular}{${columns.map((column) => (isNumberColumn(body, column) ? 'r' : 'l')).join('')}}`,
		'  \\hline',
		...(hasHeader ? [line(columns.map((column) => bold(escapeLatexText(rows[0][column])))), '  \\hline'] : []),
		...body.map((row) => line(columns.map((column) => bodyCell(row, column)))),
		'  \\hline',
		'\\end{tabular}'
	].join('\n');
	if (!caption) return table;
	return `\\begin{table}[htbp]\n  \\centering\n  \\caption{${escapeLatexText(caption)}}\n${table.replace(/^/gm, '  ')}\n\\end{table}`;
}
