import { get } from 'svelte/store';
import type * as Y from 'yjs';
import { replaceFileData } from '../../drive/item-info';
import { notifyBibliographyChanged } from '../../integrations/citations';
import { suggestingModeStore } from '../../review/suggestions';
import { showToast } from '../../ui/toasts';
import { bibliographyPaths } from './bibliography-paths';
import { applyEdits, type LabelFile, type LabelPlace } from './label-rename';
import type { LabelSource } from './label-tools.svelte';
import { applyToSharedText } from './shared-text-edits';

export interface DocumentLabelOptions {
	documentId: string;
	path: () => string;
	text: () => Y.Text | null | undefined;
	canEdit: () => boolean;
	reveal: (offset: number) => void;
}

interface StoredFile {
	id: string;
	name: string;
}

async function readFile(filesUrl: string, file: StoredFile): Promise<LabelFile | null> {
	const response = await fetch(`${filesUrl}/${file.id}`, { cache: 'no-cache' });
	return response.ok ? { path: file.name, text: await response.text() } : null;
}

export function documentLabelSource({ documentId, path, text, canEdit, reveal }: DocumentLabelOptions): LabelSource {
	const filesUrl = `/api/docs/${documentId}/files`;

	async function bibliographyFiles(source: string): Promise<StoredFile[]> {
		const names = new Set(bibliographyPaths(source, path().endsWith('.tex')).map((name) => name.split('/').pop()));
		if (names.size === 0) return [];
		const response = await fetch(filesUrl);
		const stored: StoredFile[] = response.ok ? await response.json() : [];
		return stored.filter((file, index) => names.has(file.name) && stored.findIndex((other) => other.name === file.name) === index);
	}

	function revealPlace(place: LabelPlace) {
		if (place.path === path()) reveal(place.offset);
		else showToast({ message: `Defined in ${place.path}.` });
	}

	return {
		path,
		reveal: revealPlace,
		canRename: () => canEdit() && !get(suggestingModeStore),
		notify: (message) => showToast({ message }),
		async files() {
			const source = text()?.toString() ?? '';
			const stored = await Promise.all((await bibliographyFiles(source)).map((file) => readFile(filesUrl, file)));
			return [{ path: path(), text: source }, ...stored.filter((file) => file !== null)];
		},
		async save(changes) {
			const sharedText = text();
			const own = changes.find((change) => change.path === path());
			const others = changes.filter((change) => change !== own);
			if (own && sharedText?.toString() !== own.before) throw new Error('The text changed. Try again.');
			const stored = others.length > 0 ? await bibliographyFiles(sharedText?.toString() ?? '') : [];
			for (const change of others) {
				const file = stored.find((candidate) => candidate.name === change.path);
				if (file) await replaceFileData(file.id, new File([applyEdits(change.before, change.edits)], file.name, { type: 'text/plain' }));
			}
			if (own && sharedText) applyToSharedText(sharedText, own);
			if (others.length > 0) notifyBibliographyChanged();
		}
	};
}
