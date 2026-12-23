export type ComparisonView = 'text' | 'pages';

export const CURRENT_VERSION = 'current';

const loadedPages = new Map<string, Promise<string[]>>();

async function fetchPages(url: string): Promise<string[]> {
	const response = await fetch(url);
	if (!response.ok) throw new Error((await response.text()) || 'This version could not be rendered.');
	return response.json();
}

export function versionPages(kind: 'docs' | 'projects', itemId: string, versionId: string | null): Promise<string[]> {
	if (!versionId) return Promise.resolve([]);
	const url = `/api/${kind}/${itemId}/versions/${versionId}/pages`;
	if (versionId === CURRENT_VERSION) return fetchPages(url);
	let pages = loadedPages.get(url);
	if (!pages) {
		pages = fetchPages(url);
		loadedPages.set(url, pages);
		pages.catch(() => loadedPages.delete(url));
	}
	return pages;
}

export function clearLoadedPages() {
	loadedPages.clear();
}
