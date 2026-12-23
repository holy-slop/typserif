export interface Point {
	x: number;
	y: number;
}

export interface Box extends Point {
	width: number;
	height: number;
}

interface MarkBase {
	id: string;
	page: number;
	color: string;
}

export type TextMarkupKind = 'highlight' | 'underline' | 'strikeout';
export type ShapeKind = 'rectangle' | 'ellipse';
export type LineKind = 'line' | 'arrow';

export type TextMarkup = MarkBase & { kind: TextMarkupKind; boxes: Box[] };
export type PenMark = MarkBase & { kind: 'pen'; width: number; points: Point[] };
export type ShapeMark = MarkBase & { kind: ShapeKind; width: number; box: Box };
export type LineMark = MarkBase & { kind: LineKind; width: number; start: Point; end: Point };
export type TextMark = MarkBase & { kind: 'text'; text: string; size: number; box: Box };
export type NoteMark = MarkBase & { kind: 'note'; text: string; position: Point };

export type Mark = TextMarkup | PenMark | ShapeMark | LineMark | TextMark | NoteMark;
export type WrittenMark = TextMark | NoteMark;

export const NOTE_SIZE = 18;
const CLICK_DISTANCE = 5;
const ARROW_LENGTH = 9;
const ARROW_SPREAD = Math.PI / 7;

export function newMarkId() {
	return `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 10)}`;
}

export function boxBetween(start: Point, end: Point): Box {
	return {
		x: Math.min(start.x, end.x),
		y: Math.min(start.y, end.y),
		width: Math.abs(end.x - start.x),
		height: Math.abs(end.y - start.y)
	};
}

export function boxAround(points: Point[]): Box {
	const horizontal = points.map((point) => point.x);
	const vertical = points.map((point) => point.y);
	const smallest = (values: number[]) => values.reduce((first, second) => Math.min(first, second));
	const largest = (values: number[]) => values.reduce((first, second) => Math.max(first, second));
	return boxBetween({ x: smallest(horizontal), y: smallest(vertical) }, { x: largest(horizontal), y: largest(vertical) });
}

export const corners = ({ x, y, width, height }: Box): Point[] => [
	{ x, y },
	{ x: x + width, y },
	{ x, y: y + height },
	{ x: x + width, y: y + height }
];

function grown({ x, y, width, height }: Box, by: number): Box {
	return { x: x - by, y: y - by, width: width + by * 2, height: height + by * 2 };
}

const contains = (box: Box, point: Point) => point.x >= box.x && point.x <= box.x + box.width && point.y >= box.y && point.y <= box.y + box.height;

export function arrowHead(start: Point, end: Point, width: number): [Point, Point] {
	const angle = Math.atan2(end.y - start.y, end.x - start.x);
	const length = ARROW_LENGTH + width * 2;
	const tip = (offset: number) => ({ x: end.x - length * Math.cos(angle + offset), y: end.y - length * Math.sin(angle + offset) });
	return [tip(-ARROW_SPREAD), tip(ARROW_SPREAD)];
}

export function markBounds(mark: Mark): Box {
	switch (mark.kind) {
		case 'highlight':
		case 'underline':
		case 'strikeout':
			return boxAround(mark.boxes.flatMap(corners));
		case 'pen':
			return grown(boxAround(mark.points), mark.width / 2);
		case 'rectangle':
		case 'ellipse':
			return grown(mark.box, mark.width / 2);
		case 'line':
			return grown(boxAround([mark.start, mark.end]), mark.width / 2);
		case 'arrow':
			return grown(boxAround([mark.start, mark.end, ...arrowHead(mark.start, mark.end, mark.width)]), mark.width / 2);
		case 'text':
			return mark.box;
		case 'note':
			return { ...mark.position, width: NOTE_SIZE, height: NOTE_SIZE };
	}
}

export function moveMark(mark: Mark, by: Point): Mark {
	const moved = <T extends Point>(point: T): T => ({ ...point, x: point.x + by.x, y: point.y + by.y });
	switch (mark.kind) {
		case 'highlight':
		case 'underline':
		case 'strikeout':
			return { ...mark, boxes: mark.boxes.map(moved) };
		case 'pen':
			return { ...mark, points: mark.points.map(moved) };
		case 'rectangle':
		case 'ellipse':
		case 'text':
			return { ...mark, box: moved(mark.box) };
		case 'line':
		case 'arrow':
			return { ...mark, start: moved(mark.start), end: moved(mark.end) };
		case 'note':
			return { ...mark, position: moved(mark.position) };
	}
}

function distanceToSegment(point: Point, start: Point, end: Point) {
	const across = end.x - start.x;
	const down = end.y - start.y;
	const lengthSquared = across * across + down * down;
	const along = lengthSquared === 0 ? 0 : ((point.x - start.x) * across + (point.y - start.y) * down) / lengthSquared;
	const share = Math.max(0, Math.min(1, along));
	return Math.hypot(point.x - (start.x + share * across), point.y - (start.y + share * down));
}

function touches(mark: Mark, point: Point) {
	if (mark.kind === 'highlight' || mark.kind === 'underline' || mark.kind === 'strikeout') return mark.boxes.some((box) => contains(box, point));
	if (mark.kind === 'line' || mark.kind === 'arrow') return distanceToSegment(point, mark.start, mark.end) <= CLICK_DISTANCE + mark.width / 2;
	if (mark.kind === 'pen') {
		return mark.points.some((end, index) => distanceToSegment(point, mark.points[Math.max(0, index - 1)], end) <= CLICK_DISTANCE + mark.width / 2);
	}
	return contains(grown(markBounds(mark), CLICK_DISTANCE), point);
}

export function markAtPoint(marks: Mark[], page: number, point: Point): Mark | null {
	return marks.findLast((mark) => mark.page === page && touches(mark, point)) ?? null;
}
