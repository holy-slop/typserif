import type { Mark, Point } from './marks';
import type { PdfSession } from './pdf-session.svelte';
import { clearSelectedText, copySelectedText, selectedText, type SelectedText } from './text-selection';
import { isTextMarkup, tools } from './tools';

export interface PdfAction {
	label: string;
	icon: string;
	run: () => void;
}

export interface PdfMenu {
	x: number;
	y: number;
	isList: boolean;
	actions: PdfAction[];
}

function addNoteBeside(session: PdfSession, [first]: SelectedText[]) {
	const [box] = first.boxes;
	clearSelectedText();
	session.startWriting('note', first.page, { x: box.x + box.width, y: box.y });
}

export function selectionActions(session: PdfSession): PdfAction[] {
	const selected = selectedText(session.pages);
	if (selected.length === 0) return [];
	const copy = { label: 'Copy', icon: 'mdi:content-copy', run: copySelectedText };
	if (!session.canEdit) return [copy];
	const markups = tools.flatMap(({ id, label, icon }) => {
		if (!isTextMarkup(id)) return [];
		const run = () => {
			session.markText(id, selected);
			clearSelectedText();
		};
		return [{ label, icon, run }];
	});
	return [...markups, { label: 'Add a note', icon: 'mdi:note-text-outline', run: () => addNoteBeside(session, selected) }, copy];
}

export function markActions(session: PdfSession, mark: Mark): PdfAction[] {
	const remove = { label: 'Delete', icon: 'mdi:trash-can-outline', run: () => session.remove([mark.id]) };
	if (mark.kind !== 'text' && mark.kind !== 'note') return [remove];
	return [{ label: mark.kind === 'text' ? 'Edit text' : 'Edit note', icon: 'mdi:pencil-outline', run: () => session.continueWriting(mark) }, remove];
}

export function pageActions(session: PdfSession, page: number, point: Point): PdfAction[] {
	return [
		{ label: 'Type text here', icon: 'mdi:format-text', run: () => session.startWriting('text', page, point) },
		{ label: 'Add a note here', icon: 'mdi:note-text-outline', run: () => session.startWriting('note', page, point) }
	];
}
