import { boxBetween, newMarkId, type Mark, type Point, type TextMarkupKind } from './marks';
import { textBoxesBetween, type TextRun } from './text-runs';

export type Tool = 'select' | Mark['kind'] | 'eraser';
export type DrawingTool = Exclude<Tool, 'select' | 'eraser' | 'text' | 'note'>;

export interface MarkStyle {
	color: string;
	width: number;
	size: number;
}

export const tools: { id: Tool; label: string; icon: string }[] = [
	{ id: 'select', label: 'Select and move', icon: 'mdi:cursor-default-outline' },
	{ id: 'highlight', label: 'Highlight', icon: 'mdi:marker' },
	{ id: 'underline', label: 'Underline', icon: 'mdi:format-underline' },
	{ id: 'strikeout', label: 'Strike through', icon: 'mdi:format-strikethrough-variant' },
	{ id: 'pen', label: 'Draw', icon: 'mdi:pencil-outline' },
	{ id: 'text', label: 'Type text', icon: 'mdi:format-text' },
	{ id: 'note', label: 'Add a note', icon: 'mdi:note-text-outline' },
	{ id: 'rectangle', label: 'Rectangle', icon: 'mdi:rectangle-outline' },
	{ id: 'ellipse', label: 'Ellipse', icon: 'mdi:ellipse-outline' },
	{ id: 'line', label: 'Line', icon: 'mdi:minus' },
	{ id: 'arrow', label: 'Arrow', icon: 'mdi:arrow-top-right' },
	{ id: 'eraser', label: 'Eraser', icon: 'mdi:eraser' }
];

export const palette = ['#facc15', '#ef4444', '#2563eb', '#16a34a', '#9333ea', '#111827'];
export const strokeWidths = [1, 2, 4, 8];
export const textSizes = [8, 10, 12, 14, 18, 24, 36];

const MIN_DRAG = 2;

export const isTextMarkup = (tool: Tool): tool is TextMarkupKind => ['highlight', 'underline', 'strikeout'].includes(tool);
export const isDrawingTool = (tool: Tool): tool is DrawingTool => !['select', 'eraser', 'text', 'note'].includes(tool);

export function drawnMark(tool: DrawingTool, style: MarkStyle, page: number, points: Point[], runs: TextRun[]): Mark | null {
	const start = points[0];
	const end = points[points.length - 1];
	const base = { id: newMarkId(), page, color: style.color };
	if (tool === 'pen') return { ...base, kind: tool, width: style.width, points: [...points] };
	if (Math.hypot(end.x - start.x, end.y - start.y) < MIN_DRAG) return null;
	if (tool === 'line' || tool === 'arrow') return { ...base, kind: tool, width: style.width, start, end };
	if (tool === 'rectangle' || tool === 'ellipse') return { ...base, kind: tool, width: style.width, box: boxBetween(start, end) };
	const boxes = textBoxesBetween(runs, start, end);
	return { ...base, kind: tool, boxes: boxes.length > 0 ? boxes : [boxBetween(start, end)] };
}
