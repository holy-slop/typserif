import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import type { KeyStrokeInput } from './key-format';

// key-format reads the platform once when it loads, so a separate copy is loaded as if on a Mac.
const realNavigator = Object.getOwnPropertyDescriptor(globalThis, 'navigator');
Object.defineProperty(globalThis, 'navigator', { value: { platform: 'MacIntel' }, configurable: true });
const macCopy = './key-format?mac';
const { strokeFromEvent }: typeof import('./key-format') = await import(macCopy);
if (realNavigator) Object.defineProperty(globalThis, 'navigator', realNavigator);
else delete (globalThis as { navigator?: unknown }).navigator;

function option(key: string, code: string, shiftKey = false): KeyStrokeInput {
    return { key, code, ctrlKey: false, metaKey: false, altKey: true, shiftKey };
}

describe('key format on a Mac', () => {
    test('reads Option keys from their position', () => {
        assert.equal(strokeFromEvent(option('ß', 'KeyS')), 'Alt-s');
        assert.equal(strokeFromEvent(option('…', 'Semicolon')), 'Alt-;');
        assert.equal(strokeFromEvent(option('≥', 'Period')), 'Alt-.');
        assert.equal(strokeFromEvent(option('¿', 'Slash', true)), 'Alt-?');
        assert.equal(strokeFromEvent(option('ﬁ', 'Digit5', true)), 'Alt-%');
        assert.equal(strokeFromEvent(option('∞', 'Digit5')), 'Alt-5');
    });
});
