import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { get } from 'svelte/store';
import { bindingShape, normalizeKey, splitBinding } from './key-format';
import { keybindActions } from './keybind-actions';
import { editorSettingsStore, updateEditorSettings, type KeybindMode } from '../settings';
import {
    defaultKeybinds,
    defaultKeybindsFor,
    findConflicts,
    keybindProfilesStore,
    keybindsStore,
    mergeSavedKeybinds,
    resetKeybinds,
    setKeybind,
    type Keybinds
} from './keybinds-store';

function withBindings(overrides: Partial<Keybinds>): Keybinds {
    return { ...defaultKeybinds, ...overrides };
}

describe('saved keybinds', () => {
    test('fresh users get defaults', () => {
        for (const saved of [{}, null, 'x', []]) assert.deepEqual(mergeSavedKeybinds(saved), defaultKeybinds);
    });

    test('saved values survive the upgrade', () => {
        assert.equal(mergeSavedKeybinds({ bold: 'Mod-k b' }).bold, 'Mod-k b');
    });

    test('invalid saved values fall back', () => {
        const keybinds = mergeSavedKeybinds({ bold: 'b', italic: 42 });
        assert.equal(keybinds.bold, 'Mod-b');
        assert.equal(keybinds.italic, 'Mod-i');
    });

    test('empty string stays unbound', () => {
        assert.equal(mergeSavedKeybinds({ bold: '' }).bold, '');
    });

    test('new action yields to an older saved binding', () => {
        const upgraded = mergeSavedKeybinds({ bold: 'F2' });
        assert.equal(upgraded.bold, 'F2');
        assert.equal(upgraded.renameSymbol, '');

        const bothSaved = mergeSavedKeybinds({ bold: 'F2', renameSymbol: 'F2' });
        assert.equal(bothSaved.bold, 'F2');
        assert.equal(bothSaved.renameSymbol, 'F2');
    });
});

describe('keybind conflicts', () => {
    test('shared conflict', () => {
        const conflicts = findConflicts(withBindings({ bold: 'Mod-b', italic: 'Mod-b' }));
        assert.deepEqual(conflicts.get('bold'), { kind: 'shared', with: ['italic'] });
        assert.deepEqual(conflicts.get('italic'), { kind: 'shared', with: ['bold'] });
    });

    test('prefix conflict', () => {
        const conflicts = findConflicts(withBindings({ bold: 'Mod-k', italic: 'Mod-k i' }));
        assert.deepEqual(conflicts.get('bold'), { kind: 'blocks', with: ['italic'] });
        assert.deepEqual(conflicts.get('italic'), { kind: 'blockedBy', with: ['bold'] });
    });

    test('chords sharing a first stroke are fine', () => {
        assert.equal(findConflicts(withBindings({ bold: 'Mod-k b', italic: 'Mod-k i' })).size, 0);
    });

    test('defaults have no conflicts', () => {
        for (const mode of modes) assert.equal(findConflicts(defaultKeybindsFor(mode)).size, 0, mode);
    });
});

const modes: KeybindMode[] = ['default', 'vim', 'emacs'];

/** Ctrl keys that Vim and Emacs use themselves (tests run off a Mac, where Ctrl is Mod). */
const modeKeys: Record<'vim' | 'emacs', string[]> = {
    vim: ['a', 'b', 'c', 'd', 'e', 'f', 'i', 'n', 'o', 'p', 'q', 'r', 't', 'u', 'v', 'w', 'x', 'y', '['].map((key) => `Mod-${key}`),
    emacs: ['a', 'b', 'd', 'e', 'f', 'g', 'k', 'l', 'n', 'o', 'p', 'r', 't', 'u', 'v', 'w', 'x', 'y', 'Space'].map((key) => `Mod-${key}`)
};

/** Search Everywhere keeps Ctrl+P in Vim, as in CtrlP and most editors. */
const keptInVim = new Set(['searchEverywhere']);

describe('keybind mode defaults', () => {
    test('are valid bindings', () => {
        for (const mode of modes) {
            for (const [id, key] of Object.entries(defaultKeybindsFor(mode))) assert.notEqual(bindingShape(key), null, `${mode} ${id}`);
        }
    });

    test('leave the keys of Vim and Emacs to them', () => {
        for (const mode of ['vim', 'emacs'] as const) {
            for (const [id, key] of Object.entries(defaultKeybindsFor(mode))) {
                if (mode === 'vim' && keptInVim.has(id)) continue;
                const first = splitBinding(normalizeKey(key))[0];
                assert.ok(!modeKeys[mode].includes(first), `${mode} ${id} takes ${key}`);
            }
        }
    });

    test('shortcuts outside the editor never start with Ctrl+C or Ctrl+X, so copy and cut keep working', () => {
        const editorOnly = new Set(keybindActions.filter((action) => action.group !== 'project').map((action) => action.id));
        editorOnly.delete('saveVersion');
        editorOnly.delete('focusMode');
        for (const mode of modes) {
            for (const [id, key] of Object.entries(defaultKeybindsFor(mode))) {
                if (editorOnly.has(id as never)) continue;
                const first = splitBinding(normalizeKey(key))[0];
                assert.ok(first !== 'Mod-c' && first !== 'Mod-x', `${mode} ${id} starts with ${first}`);
            }
        }
    });

    test('Emacs uses its own keys', () => {
        const emacs = defaultKeybindsFor('emacs');
        assert.equal(emacs.find, 'Ctrl-s');
        assert.equal(emacs.undo, 'Ctrl-/');
        assert.equal(emacs.toggleComment, 'Alt-;');
        assert.equal(emacs.searchEverywhere, 'Alt-x');
    });

    test('saved keybinds of a mode fall back to that mode', () => {
        const emacs = defaultKeybindsFor('emacs');
        assert.deepEqual(mergeSavedKeybinds({}, emacs), emacs);
        assert.equal(mergeSavedKeybinds({ bold: 'F2' }, emacs).italic, emacs.italic);
    });
});

describe('keybind profiles', () => {
    test('each mode keeps its own keybinds', () => {
        for (const mode of modes) resetKeybinds(mode);
        updateEditorSettings({ keybindMode: 'vim' });
        assert.deepEqual(get(keybindsStore), defaultKeybindsFor('vim'));

        setKeybind('bold', 'F3');
        setKeybind('italic', 'F4', 'emacs');
        assert.equal(get(keybindsStore).bold, 'F3');
        assert.equal(get(keybindProfilesStore).default.bold, defaultKeybinds.bold);
        assert.equal(get(keybindProfilesStore).emacs.italic, 'F4');

        updateEditorSettings({ keybindMode: 'emacs' });
        assert.equal(get(keybindsStore).italic, 'F4');
        assert.equal(get(keybindsStore).bold, defaultKeybindsFor('emacs').bold);

        resetKeybinds();
        assert.deepEqual(get(keybindsStore), defaultKeybindsFor('emacs'));
        assert.equal(get(keybindProfilesStore).vim.bold, 'F3');

        for (const mode of modes) resetKeybinds(mode);
        updateEditorSettings({ keybindMode: 'default' });
        assert.equal(get(editorSettingsStore).keybindMode, 'default');
    });
});
