import { safeSvgElement } from './safe-svg';

export type PageSize = { width: number; height: number };

export type PageContent = { kind: 'image'; url: string } | { kind: 'svg'; element: SVGSVGElement } | null;

export type ShownPage = { key: string; raw: string; content: PageContent; size: PageSize | null };

type PreparedPage = { id: number; content: PageContent; size: PageSize | null };

const LINK_START = '<a ';

function pageContent(raw: string): PageContent {
	if (raw.includes(LINK_START)) {
		const element = safeSvgElement(raw);
		return element ? { kind: 'svg', element } : null;
	}
	return raw ? { kind: 'image', url: URL.createObjectURL(new Blob([raw], { type: 'image/svg+xml' })) } : null;
}

function release(page: PreparedPage) {
	if (page.content?.kind === 'image') URL.revokeObjectURL(page.content.url);
}

const PX_PER_UNIT: Record<string, number> = { pt: 96 / 72, px: 1, '': 1 };

export function pageSize(svg: string): PageSize | null {
	const root = svg.slice(0, svg.indexOf('>') + 1);
	const width = /\swidth="([\d.]+)(pt|px)?"/.exec(root);
	const height = /\sheight="([\d.]+)(pt|px)?"/.exec(root);
	if (!width || !height) return null;
	const widthPx = parseFloat(width[1]) * PX_PER_UNIT[width[2] ?? ''];
	const heightPx = parseFloat(height[1]) * PX_PER_UNIT[height[2] ?? ''];
	return widthPx > 0 && heightPx > 0 ? { width: widthPx, height: heightPx } : null;
}

export class PageRenderer {
	private prepared = new Map<string, PreparedPage>();
	private nextId = 0;

	hasAll(rawPages: string[]) {
		return rawPages.every((raw) => this.prepared.has(raw));
	}

	prepareSome(rawPages: string[], hasTime: () => boolean) {
		let preparedCount = 0;
		for (const raw of rawPages) {
			if (this.prepared.has(raw)) continue;
			if (preparedCount > 0 && !hasTime()) break;
			this.prepare(raw);
			preparedCount++;
		}
		return preparedCount;
	}

	show(rawPages: string[], isNear: (pageNumber: number) => boolean, previous: ShownPage[]): ShownPage[] {
		const occurrences = new Map<string, number>();
		const shown = rawPages.map((raw, index) => {
			const ready = this.prepared.has(raw) || isNear(index + 1);
			if (!ready && previous[index]) return { ...previous[index], key: previous[index].key.split(':')[0] };
			const page = ready ? this.prepare(raw) : null;
			return { key: page ? String(page.id) : `blank-${index}`, raw, content: page?.content ?? null, size: page?.size ?? pageSize(raw) };
		});
		for (const page of shown) {
			const occurrence = occurrences.get(page.key) ?? 0;
			occurrences.set(page.key, occurrence + 1);
			page.key = `${page.key}:${occurrence}`;
		}
		const kept = new Set([...rawPages, ...shown.map((page) => page.raw)]);
		for (const [raw, page] of this.prepared) {
			if (kept.has(raw)) continue;
			release(page);
			this.prepared.delete(raw);
		}
		return shown;
	}

	clear() {
		for (const page of this.prepared.values()) release(page);
		this.prepared.clear();
	}

	private prepare(raw: string): PreparedPage {
		let page = this.prepared.get(raw);
		if (!page) {
			page = { id: this.nextId++, content: pageContent(raw), size: pageSize(raw) };
			this.prepared.set(raw, page);
		}
		return page;
	}
}

function pageImage(url: string) {
	const image = new Image();
	image.decoding = 'async';
	image.draggable = false;
	image.alt = '';
	image.className = 'page-image';
	image.src = url;
	return image;
}

function isShowing(node: HTMLElement, content: PageContent) {
	const current = node.firstElementChild;
	if (!content) return current === null;
	if (content.kind === 'svg') return current === content.element;
	return current instanceof HTMLImageElement && current.getAttribute('src') === content.url;
}

export function showPage(content: PageContent) {
	return (node: HTMLElement) => {
		if (isShowing(node, content)) return;
		if (!content) {
			node.replaceChildren();
		} else if (content.kind === 'svg') {
			node.replaceChildren(content.element.isConnected ? content.element.cloneNode(true) : content.element);
		} else {
			const image = pageImage(content.url);
			const swap = () => {
				if (image.isConnected || !node.isConnected) return;
				node.replaceChildren(image);
			};
			if (node.firstElementChild) image.decode().then(swap, swap);
			else swap();
		}
	};
}
