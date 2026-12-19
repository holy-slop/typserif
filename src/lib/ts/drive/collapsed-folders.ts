// Remembers which folders of a project's file tree were collapsed, per project and per browser.

const key = (projectId: string) => `project-collapsed-folders:${projectId}`;

export function loadCollapsedFolders(projectId: string, storage: Pick<Storage, 'getItem'> | undefined = globalThis.localStorage): Set<string> {
	try {
		const saved = JSON.parse(storage?.getItem(key(projectId)) ?? '[]');
		return new Set(Array.isArray(saved) ? saved.filter((path): path is string => typeof path === 'string') : []);
	} catch {
		return new Set();
	}
}

export function saveCollapsedFolders(projectId: string, collapsed: Set<string>, folders: string[], storage: Pick<Storage, 'setItem' | 'removeItem'> | undefined = globalThis.localStorage) {
	const existing = new Set(folders);
	const kept = [...collapsed].filter((path) => existing.has(path)).sort();
	try {
		if (kept.length === 0) storage?.removeItem(key(projectId));
		else storage?.setItem(key(projectId), JSON.stringify(kept));
	} catch {
		// Storage may be full or blocked; the tree still works for this visit.
	}
}

/** The same folders after `oldPath` moved to `newPath`, subfolders included. */
export function movedFolders(paths: Iterable<string>, oldPath: string, newPath: string): string[] {
	return [...paths].map((path) => (path === oldPath || path.startsWith(`${oldPath}/`) ? newPath + path.slice(oldPath.length) : path));
}
