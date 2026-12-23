import type * as Y from 'yjs';
import type { FileEdits } from './label-rename';

export function applyToSharedText(text: Y.Text, change: FileEdits) {
	if (text.toString() !== change.before) throw new Error('The text changed. Try again.');
	const lastFirst = [...change.edits].sort((first, second) => second.from - first.from);
	text.doc?.transact(() => {
		for (const edit of lastFirst) {
			text.delete(edit.from, edit.to - edit.from);
			text.insert(edit.from, edit.insert);
		}
	});
}
