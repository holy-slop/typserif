import { isMac } from './key-format';
import type { KeybindMode } from '../settings';

export type KeybindActionId =
    | 'bold'
    | 'italic'
    | 'code'
    | 'inlineMath'
    | 'toggleComment'
    | 'find'
    | 'replace'
    | 'addComment'
    | 'saveVersion'
    | 'formatDocument'
    | 'undo'
    | 'redo'
    | 'renameSymbol'
    | 'goToDefinition'
    | 'findReferences'
    | 'searchEverywhere'
    | 'findInFiles'
    | 'replaceInFiles'
    | 'focusMode';

export type KeybindGroup = 'editor' | 'language' | 'project';

export interface KeybindAction {
    id: KeybindActionId;
    label: string;
    defaultKey: string;
    group: KeybindGroup;
    /** Defaults in the Vim and Emacs keybind modes, where they differ from `defaultKey`. */
    modeKeys?: Partial<Record<Exclude<KeybindMode, 'default'>, string>>;
}

/**
 * Vim only takes Ctrl shortcuts, so on a Mac the Cmd defaults leave it alone and
 * stay. Elsewhere they would take keys such as Ctrl+F, Ctrl+B and Ctrl+E from Vim.
 */
function vim(key: string) {
    return isMac ? undefined : key;
}

export const keybindGroups: { id: KeybindGroup; label: string }[] = [
    { id: 'editor', label: 'Editor' },
    { id: 'language', label: 'Language server' },
    { id: 'project', label: 'Project' }
];

export const keybindActions: KeybindAction[] = [
    { id: 'bold', label: 'Bold', defaultKey: 'Mod-b', group: 'editor', modeKeys: { vim: vim('Mod-k b'), emacs: 'Ctrl-c Ctrl-b' } },
    { id: 'italic', label: 'Italic', defaultKey: 'Mod-i', group: 'editor', modeKeys: { vim: vim('Mod-k i'), emacs: 'Ctrl-c Ctrl-i' } },
    { id: 'code', label: 'Inline code', defaultKey: 'Mod-e', group: 'editor', modeKeys: { vim: vim('Mod-k e'), emacs: 'Ctrl-c Ctrl-t' } },
    { id: 'inlineMath', label: 'Inline math', defaultKey: 'Mod-m', group: 'editor', modeKeys: { vim: vim('Mod-k m'), emacs: 'Ctrl-c Ctrl-m' } },
    { id: 'toggleComment', label: 'Toggle line comment', defaultKey: 'Mod-/', group: 'editor', modeKeys: { emacs: 'Alt-;' } },
    { id: 'find', label: 'Find', defaultKey: 'Mod-f', group: 'editor', modeKeys: { vim: vim('Mod-k f'), emacs: 'Ctrl-s' } },
    { id: 'replace', label: 'Find and replace', defaultKey: 'Mod-h', group: 'editor', modeKeys: { emacs: 'Alt-%' } },
    { id: 'addComment', label: 'Comment on selection', defaultKey: 'Mod-Alt-m', group: 'editor', modeKeys: { emacs: 'Ctrl-c Ctrl-;' } },
    { id: 'saveVersion', label: 'Save version', defaultKey: 'Mod-s', group: 'editor', modeKeys: { emacs: 'Ctrl-Shift-s' } },
    { id: 'formatDocument', label: 'Format document', defaultKey: 'Shift-Alt-f', group: 'editor', modeKeys: { emacs: 'Ctrl-c Ctrl-q' } },
    { id: 'focusMode', label: 'Focus mode', defaultKey: 'Mod-Shift-Enter', group: 'editor' },
    { id: 'undo', label: 'Undo', defaultKey: 'Mod-z', group: 'editor', modeKeys: { emacs: 'Ctrl-/' } },
    { id: 'redo', label: 'Redo', defaultKey: isMac ? 'Mod-Shift-z' : 'Mod-y', group: 'editor', modeKeys: { vim: vim('Mod-Shift-z'), emacs: 'Ctrl-?' } },
    { id: 'renameSymbol', label: 'Rename symbol', defaultKey: 'F2', group: 'language' },
    { id: 'goToDefinition', label: 'Go to definition', defaultKey: 'F12', group: 'language', modeKeys: { emacs: 'Alt-.' } },
    { id: 'findReferences', label: 'Find references', defaultKey: 'Shift-F12', group: 'language', modeKeys: { emacs: 'Alt-?' } },
    { id: 'searchEverywhere', label: 'Search Everywhere', defaultKey: 'Mod-p', group: 'project', modeKeys: { emacs: 'Alt-x' } },
    { id: 'findInFiles', label: 'Find in Files', defaultKey: 'Mod-Shift-f', group: 'project', modeKeys: { emacs: 'Alt-s g' } },
    { id: 'replaceInFiles', label: 'Replace in Files', defaultKey: 'Mod-Shift-h', group: 'project', modeKeys: { emacs: 'Alt-s r' } }
];

export function defaultKeyFor(action: KeybindAction, mode: KeybindMode) {
    return (mode === 'default' ? undefined : action.modeKeys?.[mode]) ?? action.defaultKey;
}
