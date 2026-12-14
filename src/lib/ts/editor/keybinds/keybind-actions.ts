import { isMac } from './key-format';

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
}

export const keybindGroups: { id: KeybindGroup; label: string }[] = [
    { id: 'editor', label: 'Editor' },
    { id: 'language', label: 'Language server' },
    { id: 'project', label: 'Project' }
];

export const keybindActions: KeybindAction[] = [
    { id: 'bold', label: 'Bold', defaultKey: 'Mod-b', group: 'editor' },
    { id: 'italic', label: 'Italic', defaultKey: 'Mod-i', group: 'editor' },
    { id: 'code', label: 'Inline code', defaultKey: 'Mod-e', group: 'editor' },
    { id: 'inlineMath', label: 'Inline math', defaultKey: 'Mod-m', group: 'editor' },
    { id: 'toggleComment', label: 'Toggle line comment', defaultKey: 'Mod-/', group: 'editor' },
    { id: 'find', label: 'Find', defaultKey: 'Mod-f', group: 'editor' },
    { id: 'replace', label: 'Find and replace', defaultKey: 'Mod-h', group: 'editor' },
    { id: 'addComment', label: 'Comment on selection', defaultKey: 'Mod-Alt-m', group: 'editor' },
    { id: 'saveVersion', label: 'Save version', defaultKey: 'Mod-s', group: 'editor' },
    { id: 'formatDocument', label: 'Format document', defaultKey: 'Shift-Alt-f', group: 'editor' },
    { id: 'focusMode', label: 'Focus mode', defaultKey: 'Mod-Shift-Enter', group: 'editor' },
    { id: 'undo', label: 'Undo', defaultKey: 'Mod-z', group: 'editor' },
    { id: 'redo', label: 'Redo', defaultKey: isMac ? 'Mod-Shift-z' : 'Mod-y', group: 'editor' },
    { id: 'renameSymbol', label: 'Rename symbol', defaultKey: 'F2', group: 'language' },
    { id: 'goToDefinition', label: 'Go to definition', defaultKey: 'F12', group: 'language' },
    { id: 'findReferences', label: 'Find references', defaultKey: 'Shift-F12', group: 'language' },
    { id: 'searchEverywhere', label: 'Search Everywhere', defaultKey: 'Mod-p', group: 'project' },
    { id: 'findInFiles', label: 'Find in Files', defaultKey: 'Mod-Shift-f', group: 'project' },
    { id: 'replaceInFiles', label: 'Replace in Files', defaultKey: 'Mod-Shift-h', group: 'project' }
];
