import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { defaultKeybinds, findConflicts, mergeSavedKeybinds, type Keybinds } from './keybinds-store';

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
        assert.equal(findConflicts(defaultKeybinds).size, 0);
    });
});
