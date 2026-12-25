const LOAD_MARGIN = '200px';

export function whenVisible(node: HTMLElement, onVisible: () => void) {
	const observer = new IntersectionObserver(
		(entries) => {
			if (!entries.some((entry) => entry.isIntersecting)) return;
			observer.disconnect();
			onVisible();
		},
		{ rootMargin: LOAD_MARGIN }
	);
	observer.observe(node);
	return { destroy: () => observer.disconnect() };
}
