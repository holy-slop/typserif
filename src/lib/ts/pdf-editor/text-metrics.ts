export const TEXT_FONT = 'Helvetica, Arial, sans-serif';
export const LINE_HEIGHT = 1.2;
export const BASELINE = 0.93;
const EMPTY_WIDTH = 0.5;

let context: CanvasRenderingContext2D | null = null;

export const textLines = (text: string) => text.split('\n');

export function textSize(text: string, size: number) {
	context ??= document.createElement('canvas').getContext('2d');
	if (context) context.font = `${size}px ${TEXT_FONT}`;
	const lines = textLines(text);
	const widths = lines.map((line) => context?.measureText(line).width ?? line.length * size * EMPTY_WIDTH);
	return { width: Math.max(size * EMPTY_WIDTH, ...widths), height: lines.length * size * LINE_HEIGHT };
}

const PICTURE_SCALE = 4;

export function textPicture(text: string, size: number, color: string): string {
	const { width, height } = textSize(text, size);
	const canvas = document.createElement('canvas');
	canvas.width = Math.ceil(width * PICTURE_SCALE);
	canvas.height = Math.ceil(height * PICTURE_SCALE);
	const drawing = canvas.getContext('2d');
	if (!drawing) throw new Error('The text could not be drawn.');
	drawing.scale(PICTURE_SCALE, PICTURE_SCALE);
	drawing.font = `${size}px ${TEXT_FONT}`;
	drawing.fillStyle = color;
	textLines(text).forEach((line, index) => drawing.fillText(line, 0, size * (BASELINE + index * LINE_HEIGHT)));
	return canvas.toDataURL('image/png');
}
