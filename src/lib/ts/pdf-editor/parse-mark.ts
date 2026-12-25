import type { Box, Mark, Point } from './marks';

type Fields = Record<string, unknown>;

const COLOR = /^#[0-9a-f]{6}$/i;

const isFields = (value: unknown): value is Fields => typeof value === 'object' && value !== null;
const isNumber = (value: unknown): value is number => typeof value === 'number' && Number.isFinite(value);
const isPoint = (value: unknown): value is Point => isFields(value) && isNumber(value.x) && isNumber(value.y);
const isBox = (value: unknown): value is Box => isPoint(value) && isFields(value) && isNumber(value.width) && isNumber(value.height);
const isFilledList = <T>(value: unknown, isItem: (item: unknown) => item is T): value is T[] => Array.isArray(value) && value.length > 0 && value.every(isItem);

function hasShape(mark: Fields) {
	switch (mark.kind) {
		case 'highlight':
		case 'underline':
		case 'strikeout':
			return isFilledList(mark.boxes, isBox);
		case 'pen':
			return isNumber(mark.width) && isFilledList(mark.points, isPoint);
		case 'rectangle':
		case 'ellipse':
			return isNumber(mark.width) && isBox(mark.box);
		case 'line':
		case 'arrow':
			return isNumber(mark.width) && isPoint(mark.start) && isPoint(mark.end);
		case 'text':
			return typeof mark.text === 'string' && isNumber(mark.size) && isBox(mark.box);
		case 'note':
			return typeof mark.text === 'string' && isPoint(mark.position);
		default:
			return false;
	}
}

export function parseMark(value: unknown): Mark | null {
	if (!isFields(value) || typeof value.id !== 'string' || !isNumber(value.page)) return null;
	if (typeof value.color !== 'string' || !COLOR.test(value.color)) return null;
	return hasShape(value) ? (value as unknown as Mark) : null;
}
