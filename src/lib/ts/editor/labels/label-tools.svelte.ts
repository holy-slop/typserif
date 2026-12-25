import type { Extension } from '@codemirror/state';
import { labelNavigation } from './label-extension';
import { countUses, findDefinition, renameEdits, renameProblem, type FileEdits, type LabelFile, type LabelPlace } from './label-rename';

export interface LabelSource {
	path: () => string | null;
	files: () => Promise<LabelFile[]>;
	canRename: () => boolean;
	reveal: (place: LabelPlace) => void;
	save: (changes: FileEdits[]) => Promise<void>;
	notify: (message: string) => void;
}

export class LabelTools {
	renaming = $state<string | null>(null);
	readonly extension: Extension;

	constructor(private source: LabelSource) {
		this.extension = labelNavigation({
			path: source.path,
			goTo: (key) => void this.goTo(key),
			rename: (key) => this.startRename(key),
		});
	}

	async goTo(key: string) {
		try {
			const place = findDefinition(await this.source.files(), key, this.source.path() ?? '');
			if (place) this.source.reveal(place);
			else this.source.notify(`'${key}' is not defined in these files.`);
		} catch (error) {
			this.source.notify((error as Error).message ?? String(error));
		}
	}

	startRename(key: string) {
		if (this.source.canRename()) this.renaming = key;
		else this.source.notify('Labels can only be renamed while editing directly.');
	}

	async usesOf(key: string) {
		return countUses(await this.source.files(), key);
	}

	async rename(key: string, newKey: string) {
		const files = await this.source.files();
		const problem = renameProblem(files, key, newKey);
		if (problem) throw new Error(problem);
		await this.source.save(renameEdits(files, key, newKey));
		this.renaming = null;
		this.source.notify(`Renamed '${key}' to '${newKey}'.`);
	}
}
