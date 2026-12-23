import type { OutlineEntry } from './outline';

export interface TextEdit {
	from: number;
	to: number;
	insert: string;
}

export interface SectionMove {
	changes: TextEdit[];
	headingOffset: number;
}

const DEFAULT_GAP = '\n\n';

function sectionEnd(text: string, entries: OutlineEntry[], index: number): number {
	const next = entries.slice(index + 1).find((entry) => entry.depth <= entries[index].depth);
	return next?.offset ?? text.length;
}

function trailingBreaks(text: string): string {
	return text.match(/\n*$/)?.[0] ?? '';
}

export function canMoveSection(text: string, entries: OutlineEntry[], index: number, destination: number): boolean {
	if (!entries[index]) return false;
	return destination < entries[index].offset || destination > sectionEnd(text, entries, index);
}

export function moveSection(text: string, entries: OutlineEntry[], index: number, destination: number): SectionMove | null {
	if (!canMoveSection(text, entries, index, destination)) return null;
	const from = entries[index].offset;
	const to = sectionEnd(text, entries, index);
	const section = text.slice(from, to);
	const sectionBreaks = trailingBreaks(section);
	const sectionText = section.slice(0, section.length - sectionBreaks.length);

	if (destination < from && to === text.length) {
		const gap = trailingBreaks(text.slice(0, from)) || DEFAULT_GAP;
		return {
			changes: [
				{ from: destination, to: destination, insert: sectionText + gap },
				{ from: from - trailingBreaks(text.slice(0, from)).length, to: to - sectionBreaks.length, insert: '' },
			],
			headingOffset: destination,
		};
	}

	if (destination === text.length) {
		const textEnd = text.length - trailingBreaks(text).length;
		return {
			changes: [
				{ from, to, insert: '' },
				{ from: textEnd, to: textEnd, insert: (sectionBreaks || DEFAULT_GAP) + sectionText },
			],
			headingOffset: textEnd - section.length + (sectionBreaks || DEFAULT_GAP).length,
		};
	}

	const removal = { from, to, insert: '' };
	const insertion = { from: destination, to: destination, insert: section };
	return destination < from
		? { changes: [insertion, removal], headingOffset: destination }
		: { changes: [removal, insertion], headingOffset: destination - section.length };
}

export function siblingDestination(text: string, entries: OutlineEntry[], index: number, direction: 'up' | 'down'): number | null {
	const { depth } = entries[index];
	if (direction === 'up') {
		for (let previous = index - 1; previous >= 0 && entries[previous].depth >= depth; previous--) {
			if (entries[previous].depth === depth) return entries[previous].offset;
		}
		return null;
	}
	const next = entries.findIndex((entry, position) => position > index && entry.depth <= depth);
	return next === -1 || entries[next].depth < depth ? null : sectionEnd(text, entries, next);
}
