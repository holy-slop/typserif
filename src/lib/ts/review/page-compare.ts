export interface PagePair {
	before: number | null;
	after: number | null;
	changed: boolean;
}

function commonLengths(before: string[], after: string[]): Uint32Array[] {
	const lengths = Array.from({ length: before.length + 1 }, () => new Uint32Array(after.length + 1));
	for (let row = before.length - 1; row >= 0; row--) {
		for (let column = after.length - 1; column >= 0; column--) {
			lengths[row][column] = before[row] === after[column]
				? lengths[row + 1][column + 1] + 1
				: Math.max(lengths[row + 1][column], lengths[row][column + 1]);
		}
	}
	return lengths;
}

function pairChanges(before: number[], after: number[]): PagePair[] {
	return Array.from({ length: Math.max(before.length, after.length) }, (_, index) => ({
		before: before[index] ?? null,
		after: after[index] ?? null,
		changed: true,
	}));
}

export function pairPages(before: string[], after: string[]): PagePair[] {
	const lengths = commonLengths(before, after);
	const pairs: PagePair[] = [];
	let removed: number[] = [];
	let added: number[] = [];
	let row = 0;
	let column = 0;

	while (row < before.length || column < after.length) {
		if (row < before.length && column < after.length && before[row] === after[column]) {
			pairs.push(...pairChanges(removed, added), { before: row, after: column, changed: false });
			removed = [];
			added = [];
			row += 1;
			column += 1;
		} else if (column >= after.length || (row < before.length && lengths[row + 1][column] >= lengths[row][column + 1])) {
			removed.push(row);
			row += 1;
		} else {
			added.push(column);
			column += 1;
		}
	}
	return [...pairs, ...pairChanges(removed, added)];
}
