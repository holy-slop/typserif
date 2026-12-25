import { get } from 'svelte/store';
import { openFiles } from '../../collab/yjs-project';
import { suggestingModeStore } from '../../review/suggestions';
import { showToast } from '../../ui/toasts';
import type { LabelPlace } from './label-rename';
import type { LabelSource } from './label-tools.svelte';
import { applyToSharedText } from './shared-text-edits';

export interface ProjectLabelOptions {
	path: () => string;
	canEdit: () => boolean;
	reveal: (place: LabelPlace) => void;
}

export function projectLabelSource({ path, canEdit, reveal }: ProjectLabelOptions): LabelSource {
	return {
		path,
		reveal,
		files: async () => openFiles().map((file) => ({ path: file.path, text: file.text.toString() })),
		canRename: () => canEdit() && !get(suggestingModeStore),
		notify: (message) => showToast({ message }),
		async save(changes) {
			const files = openFiles();
			for (const change of changes) {
				const file = files.find((candidate) => candidate.path === change.path);
				if (file) applyToSharedText(file.text, change);
			}
		}
	};
}
