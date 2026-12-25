import { escapeLatexText, escapeTypstText } from '../captions';

export type GridSyntax = 'typst' | 'latex';
export type InsetCorner = 'top left' | 'top right' | 'bottom left' | 'bottom right';

export interface ZoomArea {
	x: number;
	y: number;
	size: number;
	inset: number;
	corner: InsetCorner;
	color: string;
}

export interface GridCell {
	imageCode: string;
	note: string;
}

export interface FigureGrid {
	syntax: GridSyntax;
	cells: GridCell[];
	columns: number;
	caption: string;
	label: string;
	zoom: ZoomArea | null;
}

export const defaultZoom: ZoomArea = { x: 40, y: 40, size: 20, inset: 45, corner: 'bottom right', color: 'red' };
export const insetCorners: InsetCorner[] = ['top left', 'top right', 'bottom left', 'bottom right'];
export const zoomColors = ['red', 'blue', 'green', 'orange', 'yellow', 'black', 'white'];

const ZOOM_HELPER = `#let zoom-view(picture, x: 40%, y: 40%, size: 20%, inset: 45%, corner: bottom + right, color: red) = layout(area => {
	let height = measure(block(width: area.width, picture)).height
	let factor = inset / size
	let border = 1pt + color
	block(width: area.width, height: height, {
		place(top + left, block(width: area.width, picture))
		place(top + left, dx: area.width * x, dy: height * y, rect(width: area.width * size, height: area.width * size, stroke: border))
		place(corner, box(width: area.width * inset, height: area.width * inset, clip: true, stroke: border, place(
			top + left,
			dx: -area.width * x * factor,
			dy: -height * y * factor,
			block(width: area.width * factor, picture),
		)))
	})
})`;

function cellLetter(index: number): string {
	return index < 26 ? String.fromCharCode(97 + index) : String(index + 1);
}

function noteText(index: number, note: string, escape: (text: string) => string): string {
	return `(${cellLetter(index)})${note.trim() ? ` ${escape(note.trim())}` : ""}`;
}

function cleanLabel(label: string): string {
	return label.trim().replace(/^<|>$/g, '').replace(/[^\p{L}\p{N}_\-.:]+/gu, '-').replace(/^-+|[-.:]+$/g, '');
}

function zoomSettings(zoom: ZoomArea): string {
	const corner = zoom.corner.replace(' ', ' + ');
	return `#let zoom-area = (x: ${zoom.x}%, y: ${zoom.y}%, size: ${zoom.size}%, inset: ${zoom.inset}%, corner: ${corner}, color: ${zoom.color})`;
}

function typstGrid({ cells, columns, caption, label, zoom }: FigureGrid, source: string): string {
	const rows = cells.map(({ imageCode, note }, index) => {
		const picture = imageCode.replace(/^#/, '');
		const shown = zoom ? `#zoom-view(${picture}, ..zoom-area)` : `#${picture}`;
		return `    [${shown} ${noteText(index, note, escapeTypstText)}],`;
	});
	const captionLine = caption.trim() ? [`  caption: [${escapeTypstText(caption.trim())}],`] : [];
	const labelText = cleanLabel(label);
	const figure = ['#figure(', '  grid(', `    columns: (1fr,) * ${columns},`, '    gutter: 10pt,', ...rows, '  ),', ...captionLine, `)${labelText ? ` <${labelText}>` : ""}`];
	const helper = zoom && !source.includes('#let zoom-view(') ? [ZOOM_HELPER, ''] : [];
	return [...helper, ...(zoom ? [zoomSettings(zoom)] : []), ...figure].join('\n');
}

function latexGrid({ cells, columns, caption, label }: FigureGrid): string {
	const width = (Math.floor((0.98 / columns) * 100) / 100).toFixed(2);
	const rows = cells.map(({ imageCode, note }, index) => {
		const isRowEnd = (index + 1) % columns === 0 && index + 1 < cells.length;
		return [
			`  \\begin{minipage}[t]{${width}\\linewidth}`,
			'    \\centering',
			`    ${imageCode}\\\\`,
			`    ${noteText(index, note, escapeLatexText)}`,
			`  \\end{minipage}${isRowEnd ? "\\\\[1ex]" : index + 1 < cells.length ? "\\hfill" : ""}`,
		].join('\n');
	});
	const labelText = cleanLabel(label);
	return [
		'\\begin{figure}[htbp]',
		'  \\centering',
		...rows,
		...(caption.trim() ? [`  \\caption{${escapeLatexText(caption.trim())}}`] : []),
		...(labelText ? [`  \\label{${labelText}}`] : []),
		'\\end{figure}',
	].join('\n');
}

export function buildFigureGrid(grid: FigureGrid, source: string): string {
	return grid.syntax === 'latex' ? latexGrid(grid) : typstGrid(grid, source);
}

export function zoomFromDrag(start: { x: number; y: number }, end: { x: number; y: number }, box: { width: number; height: number }) {
	const left = Math.max(0, Math.min(start.x, end.x));
	const top = Math.max(0, Math.min(start.y, end.y));
	const longest = Math.max(Math.abs(end.x - start.x), Math.abs(end.y - start.y));
	const side = Math.min(longest, box.width - left, box.height - top);
	const percent = (value: number, total: number) => Math.round((value / total) * 100);
	return { x: percent(left, box.width), y: percent(top, box.height), size: Math.max(2, percent(side, box.width)) };
}
