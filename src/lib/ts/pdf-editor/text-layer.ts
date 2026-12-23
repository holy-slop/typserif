import type { TextLayerBuilder, TextLayerBuilderRenderOptions } from 'pdfjs-dist/types/web/text_layer_builder';
import { loadPdfjs, POINTS_TO_PIXELS, type PageRenderOptions } from './pdf-document';
import './text-layer.css';

const RENDER_MARGIN = '800px 0px';

async function loadPdfViewer() {
	await loadPdfjs();
	return import('pdfjs-dist/legacy/web/pdf_viewer.mjs');
}

export function selectableText(container: HTMLElement, initial: PageRenderOptions) {
	let options = initial;
	let visible = false;
	let destroyed = false;
	let renderedScale = 0;
	let builder: TextLayerBuilder | null = null;
	let rendering = Promise.resolve();

	async function render() {
		const { document: pdf, pageNumber, scale } = options;
		if (destroyed || !visible || renderedScale === scale) return;
		const [viewer, page] = await Promise.all([loadPdfViewer(), pdf.getPage(pageNumber)]);
		if (destroyed) return;
		const viewport = page.getViewport({ scale: scale * POINTS_TO_PIXELS });
		container.style.setProperty('--total-scale-factor', String(viewport.scale * viewport.userUnit));
		if (!builder) {
			builder = new viewer.TextLayerBuilder({ pdfPage: page });
			builder.div.tabIndex = -1;
			container.replaceChildren(builder.div);
		}
		await builder.render({ viewport } as TextLayerBuilderRenderOptions);
		renderedScale = scale;
	}

	function schedule() {
		rendering = rendering.then(render).catch(() => {});
	}

	const observer = new IntersectionObserver(
		(entries) => {
			visible = entries.some((entry) => entry.isIntersecting);
			schedule();
		},
		{ rootMargin: RENDER_MARGIN }
	);
	observer.observe(container);

	return {
		update(next: PageRenderOptions) {
			options = next;
			schedule();
		},
		destroy() {
			destroyed = true;
			observer.disconnect();
			builder?.cancel();
		}
	};
}
