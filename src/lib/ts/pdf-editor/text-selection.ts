import type { Box } from './marks';
import type { PageInfo } from './pdf-document';
import { joinLines } from './text-runs';

export interface SelectedText {
	page: number;
	boxes: Box[];
}

function currentRange(): Range | null {
	const selection = window.getSelection();
	return selection && !selection.isCollapsed && selection.rangeCount > 0 ? selection.getRangeAt(0) : null;
}

function selectedNodes(layer: Element, range: Range): Text[] {
	const walker = document.createTreeWalker(layer, NodeFilter.SHOW_TEXT);
	const nodes: Text[] = [];
	while (walker.nextNode()) {
		const node = walker.currentNode as Text;
		if (node.data.trim() && range.intersectsNode(node)) nodes.push(node);
	}
	return nodes;
}

function selectedArea(node: Text, range: Range): DOMRect {
	const part = document.createRange();
	part.setStart(node, node === range.startContainer ? range.startOffset : 0);
	part.setEnd(node, node === range.endContainer ? range.endOffset : node.length);
	const text = part.getBoundingClientRect();
	const line = node.parentElement?.getBoundingClientRect() ?? text;
	const left = Math.max(text.left, line.left);
	const top = Math.max(text.top, line.top);
	return new DOMRect(left, top, Math.min(text.right, line.right) - left, Math.min(text.bottom, line.bottom) - top);
}

export function selectedText(pages: PageInfo[]): SelectedText[] {
	const range = currentRange();
	if (!range) return [];
	const selected: SelectedText[] = [];
	for (const element of document.querySelectorAll<HTMLElement>('[data-pdf-page]')) {
		const page = Number(element.dataset.pdfPage);
		const info = pages[page - 1];
		const layer = element.querySelector('.textLayer');
		if (!info || !layer || !range.intersectsNode(layer)) continue;
		const bounds = element.getBoundingClientRect();
		const across = info.width / bounds.width;
		const down = info.height / bounds.height;
		const boxes = selectedNodes(layer, range)
			.map((node) => selectedArea(node, range))
			.filter((area) => area.width > 0 && area.height > 0)
			.map((area) => ({ x: (area.x - bounds.x) * across, y: (area.y - bounds.y) * down, width: area.width * across, height: area.height * down }));
		if (boxes.length > 0) selected.push({ page, boxes: joinLines(boxes) });
	}
	return selected;
}

export function clearSelectedText() {
	window.getSelection()?.removeAllRanges();
}

export function copySelectedText() {
	document.execCommand('copy');
}
