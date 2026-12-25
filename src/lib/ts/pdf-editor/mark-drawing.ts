import type { PDFDocument, PDFFont, PDFImage } from 'pdf-lib';
import { arrowHead, NOTE_SIZE, type Box, type Mark, type Point, type TextMark } from './marks';
import { BASELINE, LINE_HEIGHT, textLines, textPicture } from './text-metrics';

export const HIGHLIGHT_OPACITY = 0.4;
const CURVE = 0.5523;

export interface Drawing {
	content: string;
	font?: PDFFont;
	image?: PDFImage;
}

const numbers = (...values: number[]) => values.map((value) => value.toFixed(3)).join(' ');
const moveTo = ({ x, y }: Point) => `${numbers(x, y)} m`;
const lineTo = ({ x, y }: Point) => `${numbers(x, y)} l`;
const rectangle = ({ x, y, width, height }: Box) => `${numbers(x, y, width, height)} re`;

export function colorParts(color: string): [number, number, number] {
	const value = parseInt(color.slice(1), 16);
	return [(value >> 16) / 255, ((value >> 8) & 255) / 255, (value & 255) / 255];
}

function stroke(color: string, width: number, path: string) {
	return `${numbers(...colorParts(color))} RG ${numbers(width)} w 1 J 1 j ${path} S`;
}

function ellipse({ x, y, width, height }: Box) {
	const [across, down] = [width / 2, height / 2];
	const [centerX, centerY] = [x + across, y + down];
	const [bendX, bendY] = [across * CURVE, down * CURVE];
	return [
		moveTo({ x: centerX + across, y: centerY }),
		`${numbers(centerX + across, centerY + bendY, centerX + bendX, centerY + down, centerX, centerY + down)} c`,
		`${numbers(centerX - bendX, centerY + down, centerX - across, centerY + bendY, centerX - across, centerY)} c`,
		`${numbers(centerX - across, centerY - bendY, centerX - bendX, centerY - down, centerX, centerY - down)} c`,
		`${numbers(centerX + bendX, centerY - down, centerX + across, centerY - bendY, centerX + across, centerY)} c h`
	].join(' ');
}

function markupLine({ x, y, width, height }: Box, share: number) {
	const position = y + height * share;
	return `${moveTo({ x, y: position })} ${lineTo({ x: x + width, y: position })}`;
}

function encodedLines(font: PDFFont, text: string) {
	try {
		return textLines(text).map((line) => font.encodeText(line).toString());
	} catch {
		return null;
	}
}

async function drawText(document: PDFDocument, font: PDFFont, mark: TextMark): Promise<Drawing> {
	const { x, y, width, height } = mark.box;
	const lines = encodedLines(font, mark.text);
	if (!lines) {
		const image = await document.embedPng(textPicture(mark.text, mark.size, mark.color));
		return { content: `${numbers(width, 0, 0, -height, x, y + height)} cm /Picture Do`, image };
	}
	const written = lines.map((line, index) => `1 0 0 -1 ${numbers(x, y + mark.size * (BASELINE + index * LINE_HEIGHT))} Tm ${line} Tj`);
	return { content: `BT /Text ${numbers(mark.size)} Tf ${numbers(...colorParts(mark.color))} rg ${written.join(' ')} ET`, font };
}

function drawNote({ x, y }: Point, color: string) {
	const line = (share: number) => `${moveTo({ x: x + 4, y: y + NOTE_SIZE * share })} ${lineTo({ x: x + NOTE_SIZE - 4, y: y + NOTE_SIZE * share })}`;
	const page = `${numbers(...colorParts(color))} rg ${rectangle({ x, y, width: NOTE_SIZE, height: NOTE_SIZE })} f`;
	return `${page} ${stroke('#ffffff', 1.5, [0.3, 0.5, 0.7].map(line).join(' '))}`;
}

export async function drawMark(document: PDFDocument, font: () => PDFFont, mark: Mark): Promise<Drawing> {
	switch (mark.kind) {
		case 'highlight':
			return { content: `/Shade gs ${numbers(...colorParts(mark.color))} rg ${mark.boxes.map(rectangle).join(' ')} f` };
		case 'underline':
			return { content: stroke(mark.color, 1, mark.boxes.map((box) => markupLine(box, 0.95)).join(' ')) };
		case 'strikeout':
			return { content: stroke(mark.color, 1, mark.boxes.map((box) => markupLine(box, 0.55)).join(' ')) };
		case 'pen':
			return { content: stroke(mark.color, mark.width, `${moveTo(mark.points[0])} ${mark.points.map(lineTo).join(' ')}`) };
		case 'rectangle':
			return { content: stroke(mark.color, mark.width, rectangle(mark.box)) };
		case 'ellipse':
			return { content: stroke(mark.color, mark.width, ellipse(mark.box)) };
		case 'line':
			return { content: stroke(mark.color, mark.width, `${moveTo(mark.start)} ${lineTo(mark.end)}`) };
		case 'arrow': {
			const [first, second] = arrowHead(mark.start, mark.end, mark.width);
			const path = [moveTo(mark.start), lineTo(mark.end), moveTo(first), lineTo(mark.end), lineTo(second)].join(' ');
			return { content: stroke(mark.color, mark.width, path) };
		}
		case 'text':
			return drawText(document, font(), mark);
		case 'note':
			return { content: drawNote(mark.position, mark.color) };
	}
}
