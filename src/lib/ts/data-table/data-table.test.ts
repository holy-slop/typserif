import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { bestInColumn, isNumberColumn, numberIn } from './best-values';
import { formatNumber } from './cell-format';
import { detectDelimiter, formatCsv, parseCsv } from './csv';
import { hasLinkedCopies, linkedCopyPath } from './linked-copies';
import { latexDataTable, typstDataTable, type TableChoices } from './table-code';

const rows = [
	['Method', 'Accuracy', 'Loss'],
	['Ours', '0.91 ± 0.02', '0.3'],
	['Base_1', '0.88 ± 0.01', '0.5']
];

const choices: TableChoices = { path: 'results.csv', rows, delimiter: ',', hasHeader: true, columns: [0, 1, 2], best: new Map([[1, 'highest'], [2, 'lowest']]), caption: '' };

describe('CSV', () => {
	test('reads quotes, line breaks and doubled quotes', () => {
		assert.deepEqual(parseCsv('a,"b, c"\r\n"say ""hi""","x\ny"\n', ','), [['a', 'b, c'], ['say "hi"', 'x\ny']]);
	});

	test('writes what it can read again', () => {
		const table = [['a', 'b, c'], ['', 'say "hi"']];
		assert.deepEqual(parseCsv(formatCsv(table), ','), table);
	});

	test('finds the delimiter', () => {
		assert.equal(detectDelimiter('a;b;c\n1,5;2,5;3'), ';');
		assert.equal(detectDelimiter('a\tb\n1\t2'), '\t');
		assert.equal(detectDelimiter('one column'), ',');
	});
});

describe('best values', () => {
	test('reads numbers with units and errors', () => {
		assert.equal(numberIn('0.91 ± 0.02', ','), 0.91);
		assert.equal(numberIn('$1,200', ','), 1200);
		assert.equal(numberIn('0,5', ';'), 0.5);
		assert.equal(numberIn('−3', ','), -3);
		assert.equal(numberIn('n/a', ','), null);
	});

	test('picks the winner of a column', () => {
		assert.equal(bestInColumn(rows.slice(1), 1, 'highest', ','), 0.91);
		assert.equal(bestInColumn(rows.slice(1), 2, 'lowest', ','), 0.3);
		assert.equal(isNumberColumn(rows.slice(1), 1), true);
		assert.equal(isNumberColumn(rows.slice(1), 0), false);
	});
});

describe('Excel cells', () => {
	test('follow the format of the cell', () => {
		assert.equal(formatNumber('0.91234', '0.00'), '0.91');
		assert.equal(formatNumber('0.5', '0.0%'), '50.0%');
		assert.equal(formatNumber('0.30000000000000004', ''), '0.3');
		assert.equal(formatNumber('45292', 'yyyy-mm-dd'), '2024-01-01');
		assert.equal(formatNumber('0.5', '[h]:mm'), '12:00');
	});

	test('copies are named after the workbook and sheet', () => {
		assert.equal(linkedCopyPath('data/results.xlsx', 'Main'), 'data/results.xlsx.Main.csv');
		assert.equal(hasLinkedCopies(['data/results.xlsx.Main.csv']), true);
		assert.equal(hasLinkedCopies(['results.csv', 'results.xlsx']), false);
	});
});

describe('table code', () => {
	test('Typst reads the file and marks the best values', () => {
		const code = typstDataTable(choices);
		assert.match(code, /csv\("results\.csv"\)/);
		assert.match(code, /"1": calc\.max, "2": calc\.min/);
		assert.match(code, /align: \(left, right, right\)/);
	});

	test('Typst reads only the chosen columns', () => {
		assert.match(typstDataTable({ ...choices, columns: [2] }), /\.map\(row => \(2,\)\.map/);
	});

	test('LaTeX escapes text and marks the best values', () => {
		const code = latexDataTable(choices);
		assert.match(code, /Ours & \\textbf\{0\.91 ± 0\.02\} & \\textbf\{0\.3\} \\\\/);
		assert.match(code, /Base\\_1/);
	});
});
