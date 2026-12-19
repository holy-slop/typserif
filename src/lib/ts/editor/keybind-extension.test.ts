import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import type { EditorView } from '@codemirror/view';
import { consumingKey } from './keybind-extension';

describe('editor shortcut commands', () => {
    test('a consuming command handles the key even when it does nothing', () => {
        let ran = false;
        const command = consumingKey(() => {
            ran = true;
            return false;
        });
        assert.equal(command({} as EditorView), true);
        assert.equal(ran, true);
    });
});
