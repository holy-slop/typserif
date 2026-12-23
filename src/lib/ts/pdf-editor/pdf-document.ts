import workerUrl from 'pdfjs-dist/legacy/build/pdf.worker.min.mjs?url';
import type { PDFDocumentProxy, RenderTask } from 'pdfjs-dist';
import type { Matrix } from './text-runs';

export const POINTS_TO_PIXELS = 96 / 72;

export type PdfDocument = PDFDocumentProxy;

export interface PageInfo {
	width: number;
	height: number;
	transform: Matrix;
}

export interface PageRenderOptions {
	document: PdfDocument;
	pageNumber: number;
	scale: number;
}

export async function loadPdfjs() {
	const pdfjs = await import('pdfjs-dist/legacy/build/pdf.mjs');
	pdfjs.GlobalWorkerOptions.workerSrc = workerUrl;
	return pdfjs;
}

export async function openPdfBytes(bytes: ArrayBuffer): Promise<PdfDocument> {
	const pdfjs = await loadPdfjs();
	return pdfjs.getDocument({ data: new Uint8Array(bytes.slice(0)) }).promise;
}

export function pageInfos(document: PdfDocument): Promise<PageInfo[]> {
	const pageNumbers = Array.from({ length: document.numPages }, (_, index) => index + 1);
	return Promise.all(
		pageNumbers.map(async (pageNumber) => {
			const page = await document.getPage(pageNumber);
			const { width, height, transform } = page.getViewport({ scale: 1 });
			return { width, height, transform: transform as Matrix };
		})
	);
}

export function renderPdfPage(canvas: HTMLCanvasElement, initial: PageRenderOptions) {
	let options = initial;
	let visible = false;
	let renderedScale = 0;
	let renderTask: RenderTask | null = null;

	async function draw() {
		if (!visible || renderedScale === options.scale) return;

		const scale = options.scale;
		renderedScale = scale;
		renderTask?.cancel();

		const page = await options.document.getPage(options.pageNumber);
		if (renderedScale !== scale) return;

		const pixelRatio = window.devicePixelRatio || 1;
		const viewport = page.getViewport({ scale: scale * POINTS_TO_PIXELS * pixelRatio });
		canvas.width = Math.floor(viewport.width);
		canvas.height = Math.floor(viewport.height);

		const context = canvas.getContext('2d');
		if (!context) return;

		renderTask = page.render({ canvas, canvasContext: context, viewport });
		await renderTask.promise.catch(() => {});
	}

	const observer = new IntersectionObserver(
		(entries) => {
			visible = entries.some((entry) => entry.isIntersecting);
			void draw();
		},
		{ rootMargin: '800px 0px' }
	);
	observer.observe(canvas);

	return {
		update(next: PageRenderOptions) {
			if (next.document !== options.document || next.pageNumber !== options.pageNumber) renderedScale = 0;
			options = next;
			void draw();
		},
		destroy() {
			observer.disconnect();
			renderTask?.cancel();
		}
	};
}
