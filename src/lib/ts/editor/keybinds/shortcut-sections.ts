import { editShortcuts, shortcutText } from './key-format';
import { keybindActions } from './keybind-actions';
import type { Keybinds } from './keybinds-store';

export interface Shortcut {
    label: string;
    key: string;
}

export interface ShortcutSection {
    title: string;
    shortcuts: Shortcut[];
}

export const projectShortcuts: Shortcut[] = [
    { label: 'Search Everywhere', key: shortcutText('Mod-p') },
    { label: 'Find in Files', key: shortcutText('Mod-Shift-f') },
    { label: 'Replace in Files', key: shortcutText('Mod-Shift-h') }
];

export const generalShortcuts: Shortcut[] = [
    { label: 'Show keyboard shortcuts', key: '?' },
    { label: 'Close a dialog or menu', key: 'Esc' }
];

const navigationShortcuts: Shortcut[] = [
    { label: 'Go to definition', key: `F12 or ${shortcutText('Mod')}-click` },
    { label: 'Rename a label, citation or symbol', key: 'F2' },
    { label: 'Find references', key: 'Shift-F12' },
    { label: 'Move a section in the outline', key: 'Alt-Up or Alt-Down' }
];

export function editorShortcuts(keybinds: Keybinds, slashCommands: boolean): Shortcut[] {
    return [
        ...(slashCommands ? [{ label: 'Slash commands', key: '/' }] : []),
        { label: 'Undo', key: shortcutText(editShortcuts.undo) },
        { label: 'Redo', key: shortcutText(editShortcuts.redo) },
        ...keybindActions.map((action) => ({ label: action.label, key: shortcutText(keybinds[action.id]) })),
        ...navigationShortcuts
    ];
}

export function allShortcutSections(keybinds: Keybinds, slashCommands: boolean): ShortcutSection[] {
    return [
        { title: 'General', shortcuts: generalShortcuts },
        { title: 'Editor', shortcuts: editorShortcuts(keybinds, slashCommands) },
        { title: 'Projects', shortcuts: projectShortcuts }
    ];
}

export function isTypingTarget(target: EventTarget | null): boolean {
    if (!(target instanceof HTMLElement)) return false;
    if (target.isContentEditable) return true;
    return ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName);
}
