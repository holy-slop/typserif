import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { BindingRecorder } from './binding-recorder';
import type { KeyInput } from './key-sequence';

type Modifiers = Partial<Pick<KeyInput, 'ctrlKey' | 'metaKey' | 'altKey' | 'shiftKey'>>;

function key(type: string, name: string, modifiers: Modifiers = {}, timeStamp = 0): KeyInput {
    return { type, key: name, code: '', ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, repeat: false, isComposing: false, timeStamp, ...modifiers };
}

const down = (name: string, modifiers: Modifiers = {}, timeStamp = 0) => key('keydown', name, modifiers, timeStamp);
const up = (name: string, modifiers: Modifiers = {}, timeStamp = 0) => key('keyup', name, modifiers, timeStamp);

describe('binding recorder', () => {
    test('records a single combo after the wait', () => {
        const recorder = new BindingRecorder();
        assert.deepEqual(recorder.handle(down('b', { ctrlKey: true })), { kind: 'waiting', binding: 'Mod-b' });
        assert.equal(recorder.first, 'Mod-b');
    });

    test('records a chord', () => {
        const recorder = new BindingRecorder();
        recorder.handle(down('k', { ctrlKey: true }));
        assert.deepEqual(recorder.handle(down('s')), { kind: 'commit', binding: 'Mod-k s' });
    });

    test('F-keys commit at once', () => {
        assert.deepEqual(new BindingRecorder().handle(down('F2')), { kind: 'commit', binding: 'F2' });
    });

    test('records a double press', () => {
        const recorder = new BindingRecorder();
        recorder.handle(down('Shift', { shiftKey: true }, 0));
        recorder.handle(up('Shift', {}, 50));
        assert.deepEqual(recorder.handle(down('Shift', { shiftKey: true }, 200)), { kind: 'commit', binding: 'Shift Shift' });
    });

    test('Escape cancels, Backspace clears, plain letters are ignored', () => {
        assert.deepEqual(new BindingRecorder().handle(down('Escape')), { kind: 'cancel' });
        assert.deepEqual(new BindingRecorder().handle(down('Backspace')), { kind: 'clear' });
        assert.deepEqual(new BindingRecorder().handle(down('Delete')), { kind: 'clear' });
        assert.deepEqual(new BindingRecorder().handle(down('a')), { kind: 'ignore' });
    });

    test('Escape after the first stroke keeps the single combo', () => {
        const recorder = new BindingRecorder();
        recorder.handle(down('b', { ctrlKey: true }));
        assert.deepEqual(recorder.handle(down('Escape')), { kind: 'commit', binding: 'Mod-b' });
    });

    test('modifiers after the first stroke are ignored until the second key', () => {
        const recorder = new BindingRecorder();
        recorder.handle(down('k', { ctrlKey: true }));
        assert.deepEqual(recorder.handle(up('Control')), { kind: 'ignore' });
        assert.deepEqual(recorder.handle(down('Shift', { shiftKey: true })), { kind: 'ignore' });
        assert.deepEqual(recorder.handle(down('S', { shiftKey: true })), { kind: 'commit', binding: 'Mod-k Shift-s' });
    });
});
