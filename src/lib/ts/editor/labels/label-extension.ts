import { Prec, type Extension } from '@codemirror/state';
import { EditorView } from '@codemirror/view';
import { LSPPlugin, jumpToDefinition } from '@codemirror/lsp-client';
import { editorShortcuts } from '../keybind-extension';
import { labelAt } from './label-search';

export interface LabelActions {
	path: () => string | null;
	goTo: (key: string) => void;
	rename: (key: string) => void;
}

function keyAt(view: EditorView, actions: LabelActions, offset: number): string | null {
	const path = actions.path();
	return path ? (labelAt(view.state.doc.toString(), path, offset)?.key ?? null) : null;
}

function runAtCursor(actions: LabelActions, run: (key: string) => void) {
	return (view: EditorView) => {
		const key = keyAt(view, actions, view.state.selection.main.head);
		if (!key) return false;
		run(key);
		return true;
	};
}

function hasOpenModifier(event: MouseEvent | KeyboardEvent): boolean {
	const isMac = /Mac|iPhone|iPad/.test(navigator.platform);
	return (isMac ? event.metaKey : event.ctrlKey) && !event.altKey && !event.shiftKey;
}

function openFromClick(event: MouseEvent, view: EditorView, actions: LabelActions): boolean {
	if (event.button !== 0 || !hasOpenModifier(event)) return false;
	const offset = view.posAtCoords({ x: event.clientX, y: event.clientY });
	if (offset === null) return false;
	const key = keyAt(view, actions, offset);
	if (!key && !(LSPPlugin.get(view) && view.state.wordAt(offset))) return false;
	event.preventDefault();
	view.dispatch({ selection: { anchor: offset } });
	if (key) actions.goTo(key);
	else jumpToDefinition(view);
	return true;
}

function showPointer(view: EditorView, active: boolean) {
	view.contentDOM.style.cursor = active ? 'pointer' : '';
}

export function labelNavigation(actions: LabelActions): Extension {
	return Prec.high([
		editorShortcuts(
			{
				goToDefinition: runAtCursor(actions, actions.goTo),
				renameSymbol: runAtCursor(actions, actions.rename),
			},
			{ first: true },
		),
		EditorView.domEventHandlers({
			mousedown: (event, view) => openFromClick(event, view, actions),
			mousemove: (event, view) => {
				showPointer(view, hasOpenModifier(event));
				return false;
			},
			keyup: (_event, view) => {
				showPointer(view, false);
				return false;
			},
		}),
	]);
}
