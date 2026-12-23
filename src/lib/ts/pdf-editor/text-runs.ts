import type { PDFPageProxy } from 'pdfjs-dist';
import { boxAround, boxBetween, type Box, type Point } from './marks';

const ASCENT = 0.8;
const DESCENT = 0.2;
const TEXT_REACH = 24;
const SAME_LINE_OVERLAP = 0.5;

export type Matrix = [number, number, number, number, number, number];

export interface TextRun {
	box: Box;
	isHorizontal: boolean;
}

export function combined(first: number[], second: number[]): Matrix {
	return [
		first[0] * second[0] + first[2] * second[1],
		first[1] * second[0] + first[3] * second[1],
		first[0] * second[2] + first[2] * second[3],
		first[1] * second[2] + first[3] * second[3],
		first[0] * second[4] + first[2] * second[5] + first[4],
		first[1] * second[4] + first[3] * second[5] + first[5]
	];
}

export function textRun(transform: Matrix, length: number): TextRun {
	const [across, down, up, sideways, left, baseline] = transform;
	const angle = Math.atan2(down, across);
	const height = Math.hypot(up, sideways);
	const pointAt = (along: number, above: number) => ({
		x: left + along * Math.cos(angle) + above * Math.sin(angle),
		y: baseline + along * Math.sin(angle) - above * Math.cos(angle)
	});
	const box = boxAround([pointAt(0, height * ASCENT), pointAt(length, height * ASCENT), pointAt(0, -height * DESCENT), pointAt(length, -height * DESCENT)]);
	return { box, isHorizontal: Math.abs(Math.sin(angle)) < 0.01 };
}

export async function loadTextRuns(page: PDFPageProxy): Promise<TextRun[]> {
	const viewport = page.getViewport({ scale: 1 });
	const { items } = await page.getTextContent();
	return items.flatMap((item) =>
		'str' in item && item.str.trim() && item.width > 0 ? [textRun(combined(viewport.transform, item.transform), item.width * viewport.userUnit)] : []
	);
}

function distanceTo({ x, y, width, height }: Box, point: Point) {
	return Math.hypot(Math.max(x - point.x, 0, point.x - x - width), Math.max(y - point.y, 0, point.y - y - height));
}

function nearestRun(runs: TextRun[], point: Point) {
	let nearest = -1;
	let shortest = Infinity;
	runs.forEach((run, index) => {
		const distance = distanceTo(run.box, point);
		if (distance >= shortest) return;
		nearest = index;
		shortest = distance;
	});
	return { index: nearest, distance: shortest };
}

function clipped({ box, isHorizontal }: TextRun, from: number | null, to: number | null): Box {
	if (!isHorizontal) return box;
	const right = box.x + box.width;
	const start = Math.min(right, Math.max(box.x, from ?? box.x));
	const end = Math.max(start, Math.min(right, to ?? right));
	return { ...box, x: start, width: end - start };
}

function isSameLine(first: Box, second: Box) {
	const overlap = Math.min(first.y + first.height, second.y + second.height) - Math.max(first.y, second.y);
	const gap = Math.max(first.x, second.x) - Math.min(first.x + first.width, second.x + second.width);
	return overlap > Math.min(first.height, second.height) * SAME_LINE_OVERLAP && gap < Math.max(first.height, second.height);
}

export function joinLines(boxes: Box[]) {
	const lines: Box[] = [];
	for (const box of boxes) {
		const line = lines.at(-1);
		if (!line || !isSameLine(line, box)) {
			lines.push(box);
			continue;
		}
		const topLeft = { x: Math.min(line.x, box.x), y: Math.min(line.y, box.y) };
		const bottomRight = { x: Math.max(line.x + line.width, box.x + box.width), y: Math.max(line.y + line.height, box.y + box.height) };
		lines[lines.length - 1] = boxBetween(topLeft, bottomRight);
	}
	return lines;
}

export function textBoxesBetween(runs: TextRun[], start: Point, end: Point): Box[] {
	const first = nearestRun(runs, start);
	const last = nearestRun(runs, end);
	if (first.index === -1 || first.distance > TEXT_REACH) return [];
	const isForward = first.index < last.index || (first.index === last.index && start.x <= end.x);
	const [from, to] = isForward ? [first.index, last.index] : [last.index, first.index];
	const [left, right] = isForward ? [start.x, end.x] : [end.x, start.x];
	const boxes = runs.slice(from, to + 1).map((run, offset) => clipped(run, offset === 0 ? left : null, from + offset === to ? right : null));
	return joinLines(boxes.filter((box) => box.width > 0));
}
