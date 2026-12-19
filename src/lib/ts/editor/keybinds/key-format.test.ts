import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { bareModifier, bindingShape, keyLabels, normalizeKey, shortcutText, strokeFromEvent, type KeyStrokeInput } from './key-format';

function key(name: string, modifiers: Partial<KeyStrokeInput> = {}): KeyStrokeInput {
    return { key: name, code: '', ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, ...modifiers };
}

describe('key format', () => {
    test('normalizes each stroke of a chord', () => {
        assert.equal(normalizeKey('Shift-Mod-K S'), 'Mod-Shift-k s');
        assert.equal(normalizeKey('Ctrl Ctrl'), 'Mod Mod');
    });

    test('classifies shapes', () => {
        assert.equal(bindingShape('Mod-b'), 'single');
        assert.equal(bindingShape('F2'), 'single');
        assert.equal(bindingShape('Shift-F12'), 'single');
        assert.equal(bindingShape('Mod-k s'), 'chord');
        assert.equal(bindingShape('Alt-k Shift-s'), 'chord');
        assert.equal(bindingShape('Shift Shift'), 'double');
        assert.equal(bindingShape('Mod Mod'), 'double');
    });

    test('rejects invalid bindings', () => {
        for (const bad of ['', 'b', 'Shift-a', 'Shift-a s', 'F2 s', 'Mod-k s t', 'Mod-k Shift', 'Shift Alt', 'b b', 'Shift']) {
            assert.equal(bindingShape(bad), null, bad);
        }
    });

    test('labels strokes', () => {
        assert.deepEqual(keyLabels('Mod-k s'), [['Ctrl', 'K'], ['S']]);
        assert.equal(shortcutText('Mod-k Mod-s'), 'Ctrl+K Ctrl+S');
        assert.equal(shortcutText('Shift Shift'), 'Shift Shift');
        assert.equal(shortcutText(''), '');
    });

    test('reads strokes from events', () => {
        assert.equal(strokeFromEvent(key('s')), null);
        assert.equal(strokeFromEvent(key('s'), { plain: true }), 's');
        assert.equal(strokeFromEvent(key('K', { ctrlKey: true, shiftKey: true })), 'Mod-Shift-k');
        assert.equal(strokeFromEvent(key('Shift', { shiftKey: true }), { plain: true }), null);
        assert.equal(strokeFromEvent(key('%', { altKey: true, shiftKey: true })), 'Alt-%');
        assert.equal(strokeFromEvent(key('?', { ctrlKey: true, shiftKey: true })), 'Mod-?');
        assert.equal(bareModifier(key('Control')), 'Mod');
        assert.equal(bareModifier(key('Meta')), null);
    });
});
