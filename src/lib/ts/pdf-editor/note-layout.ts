export const NOTE_CARD_WIDTH = 220;
export const NOTE_CARD_GAP = 12;
export const NOTES_SPACE = NOTE_CARD_WIDTH + NOTE_CARD_GAP * 2;

const SPACE_BETWEEN = 8;

export interface NoteCard {
	top: number;
	height: number;
}

function pushedDown(cards: NoteCard[]): NoteCard[] {
	let nextFree = 0;
	return cards.map(({ top, height }) => {
		const placed = Math.max(top, nextFree);
		nextFree = placed + height + SPACE_BETWEEN;
		return { top: placed, height };
	});
}

function pushedUp(cards: NoteCard[], pageHeight: number): NoteCard[] {
	let limit = pageHeight;
	return cards.toReversed().map(({ top, height }) => {
		const placed = Math.min(top, limit - height);
		limit = placed - SPACE_BETWEEN;
		return { top: placed, height };
	}).toReversed();
}

export function noteCardTops(cards: NoteCard[], pageHeight: number): number[] {
	return pushedDown(pushedUp(pushedDown(cards), pageHeight)).map((card) => card.top);
}
