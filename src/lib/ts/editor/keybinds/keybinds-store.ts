import { derived, get, writable } from 'svelte/store';
import { defaultKeyFor, keybindActions, type KeybindActionId } from './keybind-actions';
import { bindingShape, normalizeKey, shortcutText, splitBinding } from './key-format';
import { editorSettingsStore, keybindModeOptions, type KeybindMode } from '../settings';

export type Keybinds = Record<KeybindActionId, string>;
export type KeybindProfiles = Record<KeybindMode, Keybinds>;

const keybindModes = keybindModeOptions.map((option) => option.value);

export function defaultKeybindsFor(mode: KeybindMode) {
    return Object.fromEntries(keybindActions.map((action) => [action.id, defaultKeyFor(action, mode)])) as Keybinds;
}

export const defaultKeybinds = defaultKeybindsFor('default');

const defaultProfiles = Object.fromEntries(keybindModes.map((mode) => [mode, defaultKeybindsFor(mode)])) as KeybindProfiles;

/** The default mode keeps the storage key it had before Vim and Emacs got their own keybinds. */
function storageKey(mode: KeybindMode) {
    return mode === 'default' ? 'editor-keybinds' : `editor-keybinds-${mode}`;
}

function isValidValue(value: unknown): value is string {
    return typeof value === 'string' && (value === '' || bindingShape(value) !== null);
}

/**
 * Builds the keybinds from saved localStorage data. Actions missing from the
 * saved data get their default, unless an action the user already had uses
 * that key: then the new action starts unbound so the user's binding keeps working.
 */
export function mergeSavedKeybinds(saved: unknown, defaults: Keybinds = defaultKeybinds): Keybinds {
    if (!saved || typeof saved !== 'object' || Array.isArray(saved)) return { ...defaults };
    const record = saved as Record<string, unknown>;
    const keybinds = { ...defaults };
    const savedIds = keybindActions.filter((action) => action.id in record).map((action) => action.id);
    for (const id of savedIds) {
        if (isValidValue(record[id])) keybinds[id] = record[id];
    }
    if (savedIds.length === 0) return keybinds;
    const usedKeys = new Set(savedIds.map((id) => normalizeKey(keybinds[id])).filter(Boolean));
    for (const action of keybindActions) {
        if (!savedIds.includes(action.id) && usedKeys.has(normalizeKey(defaults[action.id]))) keybinds[action.id] = '';
    }
    return keybinds;
}

function loadSaved(mode: KeybindMode): Keybinds {
    if (typeof window === 'undefined') return defaultProfiles[mode];
    try {
        const saved = localStorage.getItem(storageKey(mode));
        return saved === null ? defaultProfiles[mode] : mergeSavedKeybinds(JSON.parse(saved), defaultProfiles[mode]);
    } catch {
        return defaultProfiles[mode];
    }
}

/** The keybinds of every keybind mode. Each mode keeps its own, so switching modes never loses changes. */
export const keybindProfilesStore = writable<KeybindProfiles>(
    Object.fromEntries(keybindModes.map((mode) => [mode, loadSaved(mode)])) as KeybindProfiles
);

if (typeof window !== 'undefined') {
    let stored: Partial<KeybindProfiles> = {};
    keybindProfilesStore.subscribe((profiles) => {
        for (const mode of keybindModes) {
            if (profiles[mode] === stored[mode]) continue;
            // A mode nobody changed stays unsaved, so it picks up new defaults.
            if (stored[mode] === undefined && profiles[mode] === defaultProfiles[mode]) continue;
            try {
                localStorage.setItem(storageKey(mode), JSON.stringify(profiles[mode]));
            } catch {}
        }
        stored = profiles;
    });
}

function activeMode() {
    return get(editorSettingsStore).keybindMode;
}

function setProfile(mode: KeybindMode, keybinds: Keybinds) {
    keybindProfilesStore.update((profiles) => ({ ...profiles, [mode]: keybinds }));
}

const activeKeybinds = derived([keybindProfilesStore, editorSettingsStore], ([profiles, settings]) => profiles[settings.keybindMode] ?? profiles.default);

/** The keybinds of the keybind mode chosen in the editor settings. Setting it changes that mode's keybinds. */
export const keybindsStore = {
    subscribe: activeKeybinds.subscribe,
    set(keybinds: Keybinds) {
        setProfile(activeMode(), keybinds);
    }
};

export function setKeybind(id: KeybindActionId, key: string, mode: KeybindMode = activeMode()) {
    setProfile(mode, { ...get(keybindProfilesStore)[mode], [id]: key });
}

export function resetKeybinds(mode: KeybindMode = activeMode()) {
    setProfile(mode, { ...defaultProfiles[mode] });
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
