import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { KeySequenceTracker, type ActiveBindings, type KeyInput } from './key-sequence';

type Modifiers = Partial<Pick<KeyInput, 'ctrlKey' | 'metaKey' | 'altKey' | 'shiftKey' | 'repeat' | 'isComposing'>>;

function key(type: KeyInput['type'], name: string, modifiers: Modifiers = {}, timeStamp = 0): KeyInput {
    return { type, key: name, code: '', ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, repeat: false, isComposing: false, timeStamp, ...modifiers };
}

const down = (name: string, modifiers: Modifiers = {}, timeStamp = 0) => key('keydown', name, modifiers, timeStamp);
const up = (name: string, modifiers: Modifiers = {}, timeStamp = 0) => key('keyup', name, modifiers, timeStamp);

function bindings({ singles = [], chords = [], doubles = [] }: { singles?: string[]; chords?: string[]; doubles?: string[] }): ActiveBindings {
    return { singles: new Set(singles), chords: new Set(chords), doubles: new Set(doubles) };
}

describe('key sequence tracker', () => {
    test('single combo matches, also on repeat', () => {
        const tracker = new KeySequenceTracker();
        const active = bindings({ singles: ['Mod-z'] });
        assert.deepEqual(tracker.handle(down('z', { ctrlKey: true }), active), { kind: 'match', binding: 'Mod-z' });
        assert.deepEqual(tracker.handle(down('z', { ctrlKey: true, repeat: true }), active), { kind: 'match', binding: 'Mod-z' });
    });

    test('chord prefix goes pending, completes with a plain key', () => {
        const tracker = new KeySequenceTracker();
        const active = bindings({ chords: ['Mod-k s'] });
        assert.deepEqual(tracker.handle(down('k', { ctrlKey: true }), active), { kind: 'pending', prefix: 'Mod-k' });
        assert.deepEqual(tracker.handle(down('s'), active), { kind: 'match', binding: 'Mod-k s' });
        assert.equal(tracker.pending, null);
    });

    test('wrong second stroke is unmatched', () => {
        const tracker = new KeySequenceTracker();
        const active = bindings({ chords: ['Mod-k s'] });
        tracker.handle(down('k', { ctrlKey: true }), active);
        assert.deepEqual(tracker.handle(down('x'), active), { kind: 'unmatched', sequence: 'Mod-k x' });
    });

    test('Escape cancels a pending chord', () => {
        const tracker = new KeySequenceTracker();
        const active = bindings({ chords: ['Mod-k s'] });
        tracker.handle(down('k', { ctrlKey: true }), active);
        assert.deepEqual(tracker.handle(down('Escape'), active), { kind: 'swallow' });
        assert.deepEqual(tracker.handle(down('s'), active), { kind: 'none' });
    });

    test('chord prefix beats a single', () => {
        const tracker = new KeySequenceTracker();
        const active = bindings({ singles: ['Mod-k'], chords: ['Mod-k s'] });
        assert.deepEqual(tracker.handle(down('k', { ctrlKey: true }), active), { kind: 'pending', prefix: 'Mod-k' });
    });

    test('modifier keydown while pending is ignored', () => {
        const tracker = new KeySequenceTracker();
        const active = bindings({ chords: ['Mod-k Shift-s'] });
        tracker.handle(down('k', { ctrlKey: true }), active);
        assert.deepEqual(tracker.handle(down('Shift', { shiftKey: true }), active), { kind: 'none' });
        assert.equal(tracker.pending, 'Mod-k');
        assert.deepEqual(tracker.handle(down('S', { shiftKey: true }), active), { kind: 'match', binding: 'Mod-k Shift-s' });
    });

    test('double shift within 400 ms matches', () => {
        const tracker = new KeySequenceTracker();
        const active = bindings({ doubles: ['Shift Shift'] });
        tracker.handle(down('Shift', { shiftKey: true }, 0), active);
        tracker.handle(up('Shift', {}, 50), active);
        assert.deepEqual(tracker.handle(down('Shift', { shiftKey: true }, 300), active), { kind: 'match', binding: 'Shift Shift' });
    });

    test('double shift too slow does not match', () => {
        const tracker = new KeySequenceTracker();
        const active = bindings({ doubles: ['Shift Shift'] });
        tracker.handle(down('Shift', { shiftKey: true }, 0), active);
        tracker.handle(up('Shift', {}, 50), active);
        assert.deepEqual(tracker.handle(down('Shift', { shiftKey: true }, 451), active), { kind: 'none' });
    });

    test('typing capitals never double-taps', () => {
        const tracker = new KeySequenceTracker();
        const active = bindings({ doubles: ['Shift Shift'] });
        const results = [
            tracker.handle(down('Shift', { shiftKey: true }, 0), active),
            tracker.handle(down('A', { shiftKey: true }, 20), active),
            tracker.handle(up('Shift', {}, 40), active),
            tracker.handle(down('Shift', { shiftKey: true }, 100), active),
            tracker.handle(down('B', { shiftKey: true }, 120), active)
        ];
        assert.ok(results.every((result) => result.kind !== 'match'));
    });

    test('held modifier with another modifier is not a tap', () => {
        const tracker = new KeySequenceTracker();
        const active = bindings({ doubles: ['Shift Shift'] });
        tracker.handle(down('Shift', { shiftKey: true, ctrlKey: true }, 0), active);
        tracker.handle(up('Shift', { ctrlKey: true }, 50), active);
        assert.deepEqual(tracker.handle(down('Shift', { shiftKey: true, ctrlKey: true }, 100), active), { kind: 'none' });
    });

    test('IME composition is ignored', () => {
        const tracker = new KeySequenceTracker();
        const active = bindings({ chords: ['Mod-k s'] });
        assert.deepEqual(tracker.handle(down('k', { ctrlKey: true, isComposing: true }), active), { kind: 'none' });
        assert.equal(tracker.pending, null);
    });
});
