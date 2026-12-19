import type { Extension } from '@codemirror/state';
import type { EditorView } from '@codemirror/view';
import { CodeMirror, vim } from '@replit/codemirror-vim';
import { EmacsHandler, emacs } from '@replit/codemirror-emacs';
import { redoEdit, undoEdit } from './undo';

let historyRouted = false;

/**
 * Vim and Emacs undo through CodeMirror's own history, which the collaborative editor does not
 * keep, so their undo keys (u, Ctrl+R, C-/, C-x u) did nothing. They now use the shared undo.
 */
function routeHistory() {
    if (historyRouted) return;
    historyRouted = true;
    CodeMirror.commands.undo = (cm: { cm6: EditorView }) => undoEdit(cm.cm6);
    CodeMirror.commands.redo = (cm: { cm6: EditorView }) => redoEdit(cm.cm6);
    EmacsHandler.bindKey('C-/|C-x u|S-C--|C-z', (view: EditorView) => undoEdit(view));
    EmacsHandler.bindKey('S-C-/|S-C-x u|C--|S-C-z', (view: EditorView) => redoEdit(view));
}

export function vimMode(): Extension {
    routeHistory();
    return vim();
}

export function emacsMode(): Extension {
    routeHistory();
    return emacs();
}
