import { shortcutText } from './key-format';
import { keybindActions, type KeybindGroup } from './keybind-actions';
import type { Keybinds } from './keybinds-store';

export interface Shortcut {
    label: string;
    key: string;
}

export interface ShortcutSection {
    title: string;
    shortcuts: Shortcut[];
}

export const generalShortcuts: Shortcut[] = [
    { label: 'Show keyboard shortcuts', key: '?' },
    { label: 'Close a dialog or menu', key: 'Esc' }
];

function shortcutsIn(keybinds: Keybinds, ...groups: KeybindGroup[]): Shortcut[] {
    return keybindActions
        .filter((action) => groups.includes(action.group))
        .map((action) => ({ label: action.label, key: shortcutText(keybinds[action.id]) }));
}

const navigationShortcuts: Shortcut[] = [
    { label: 'Go to definition', key: `${shortcutText('Mod')}-click` },
    { label: 'Move a section in the outline', key: 'Alt-Up or Alt-Down' }
];

export function projectShortcuts(keybinds: Keybinds): Shortcut[] {
    return shortcutsIn(keybinds, 'project');
}

export function editorShortcuts(keybinds: Keybinds, slashCommands: boolean): Shortcut[] {
    return [
        ...(slashCommands ? [{ label: 'Slash commands', key: '/' }] : []),
        ...shortcutsIn(keybinds, 'editor', 'language'),
        ...navigationShortcuts
    ];
}

export function allShortcutSections(keybinds: Keybinds, slashCommands: boolean): ShortcutSection[] {
    return [
        { title: 'General', shortcuts: generalShortcuts },
        { title: 'Editor', shortcuts: editorShortcuts(keybinds, slashCommands) },
        { title: 'Projects', shortcuts: projectShortcuts(keybinds) }
    ];
}

export function isTypingTarget(target: EventTarget | null): boolean {
    if (!(target instanceof HTMLElement)) return false;
    if (target.isContentEditable) return true;
    return ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName);
}
