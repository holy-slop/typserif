import { get, writable } from 'svelte/store';
import { keybindActions, type KeybindActionId } from './keybind-actions';
import { bindingShape, normalizeKey, shortcutText, splitBinding } from './key-format';

export type Keybinds = Record<KeybindActionId, string>;

export const defaultKeybinds = Object.fromEntries(
    keybindActions.map((action) => [action.id, action.defaultKey])
) as Keybinds;

const STORAGE_KEY = 'editor-keybinds';

function isValidValue(value: unknown): value is string {
    return typeof value === 'string' && (value === '' || bindingShape(value) !== null);
}

/**
 * Builds the keybinds from saved localStorage data. Actions missing from the
 * saved data get their default, unless an action the user already had uses
 * that key: then the new action starts unbound so the user's binding keeps working.
 */
export function mergeSavedKeybinds(saved: unknown): Keybinds {
    if (!saved || typeof saved !== 'object' || Array.isArray(saved)) return { ...defaultKeybinds };
    const record = saved as Record<string, unknown>;
    const keybinds = { ...defaultKeybinds };
    const savedIds = keybindActions.filter((action) => action.id in record).map((action) => action.id);
    for (const id of savedIds) {
        if (isValidValue(record[id])) keybinds[id] = record[id];
    }
    if (savedIds.length === 0) return keybinds;
    const usedKeys = new Set(savedIds.map((id) => normalizeKey(keybinds[id])).filter(Boolean));
    for (const action of keybindActions) {
        if (!savedIds.includes(action.id) && usedKeys.has(normalizeKey(action.defaultKey))) keybinds[action.id] = '';
    }
    return keybinds;
}

function loadSaved(): Keybinds {
    if (typeof window === 'undefined') return defaultKeybinds;
    try {
        return mergeSavedKeybinds(JSON.parse(localStorage.getItem(STORAGE_KEY) ?? '{}'));
    } catch {
        return defaultKeybinds;
    }
}

export const keybindsStore = writable<Keybinds>(loadSaved());

if (typeof window !== 'undefined') {
    keybindsStore.subscribe((keybinds) => {
        try {
            localStorage.setItem(STORAGE_KEY, JSON.stringify(keybinds));
        } catch {}
    });
}

export function setKeybind(id: KeybindActionId, key: string) {
    keybindsStore.update((keybinds) => ({ ...keybinds, [id]: key }));
}

export function resetKeybinds() {
    keybindsStore.set(defaultKeybinds);
}

export function currentKeybind(id: KeybindActionId) {
    return get(keybindsStore)[id];
}

export function withShortcut(label: string, id: KeybindActionId) {
    const shortcut = shortcutText(currentKeybind(id));
    return shortcut ? `${label} (${shortcut})` : label;
}

export type KeybindConflict = { kind: 'shared' | 'blocks' | 'blockedBy'; with: KeybindActionId[] };

/** Finds actions that share a binding, and single combos that block a chord starting with them. */
export function findConflicts(keybinds: Keybinds) {
    const bound = keybindActions
        .map((action) => ({ id: action.id, key: normalizeKey(keybinds[action.id]) }))
        .filter((entry) => entry.key);
    const firstStroke = (key: string) => (bindingShape(key) === 'chord' ? splitBinding(key)[0] : null);
    const conflicts = new Map<KeybindActionId, KeybindConflict>();
    for (const entry of bound) {
        const others = bound.filter((other) => other !== entry);
        const candidates: KeybindConflict[] = [
            { kind: 'shared', with: others.filter((other) => other.key === entry.key).map((other) => other.id) },
            { kind: 'blocks', with: others.filter((other) => firstStroke(other.key) === entry.key).map((other) => other.id) },
            { kind: 'blockedBy', with: others.filter((other) => other.key === firstStroke(entry.key)).map((other) => other.id) }
        ];
        const conflict = candidates.find((candidate) => candidate.with.length > 0);
        if (conflict) conflicts.set(entry.id, conflict);
    }
    return conflicts;
}
