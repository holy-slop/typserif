import { afterEach, beforeEach, describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { get } from 'svelte/store';
import { defaultKeybinds, keybindsStore, setKeybind } from './keybinds-store';
import type { KeybindActionId } from './keybind-actions';
import { handleShortcutEvent, pendingChordStore, registerShortcut, shortcutNoticeStore, suspendShortcuts, type ShortcutHandler, type ShortcutScope } from './shortcut-manager';

const inner = { name: 'inside the editor' };
const outside = { name: 'somewhere else' };
const editorElement = { contains: (node: unknown) => node === inner } as unknown as Element;
const editorScope: ShortcutScope = { within: () => editorElement };

interface FakeEvent {
    prevented: boolean;
    stopped: boolean;
}

function press(name: string, { ctrlKey = false, shiftKey = false, target = inner as object } = {}) {
    const event = {
        type: 'keydown',
        key: name,
        code: '',
        ctrlKey,
        metaKey: false,
        altKey: false,
        shiftKey,
        repeat: false,
        isComposing: false,
        timeStamp: 0,
        target,
        prevented: false,
        stopped: false,
        preventDefault() {
            this.prevented = true;
        },
        stopPropagation() {
            this.stopped = true;
        }
    };
    handleShortcutEvent(event as unknown as KeyboardEvent);
    return event as FakeEvent;
}

let unregisters: (() => void)[] = [];

function register(id: KeybindActionId, handler: ShortcutHandler, scope?: ShortcutScope) {
    unregisters.push(registerShortcut(id, handler, scope));
}

function counter(result = true) {
    const calls = { count: 0 };
    const handler: ShortcutHandler = () => {
        calls.count += 1;
        return result;
    };
    return { calls, handler };
}

describe('shortcut manager', () => {
    beforeEach(() => keybindsStore.set({ ...defaultKeybinds }));
    afterEach(() => {
        for (const unregister of unregisters) unregister();
        unregisters = [];
        press('Escape');
    });

    test('runs a page handler and prevents default', () => {
        const save = counter();
        register('saveVersion', save.handler);
        const event = press('s', { ctrlKey: true });
        assert.equal(save.calls.count, 1);
        assert.equal(event.prevented, true);
    });

    test('editor scope only inside its element', () => {
        const bold = counter();
        register('bold', bold.handler, editorScope);
        press('b', { ctrlKey: true, target: inner });
        assert.equal(bold.calls.count, 1);
        const event = press('b', { ctrlKey: true, target: outside });
        assert.equal(bold.calls.count, 1);
        assert.equal(event.prevented, false);
    });

    test('editor shortcut prevents default but keeps bubbling to the editor', () => {
        register('bold', counter().handler, editorScope);
        const event = press('b', { ctrlKey: true });
        assert.equal(event.prevented, true);
        assert.equal(event.stopped, false);
    });

    test('page shortcut stops the event', () => {
        register('saveVersion', counter().handler);
        assert.equal(press('s', { ctrlKey: true }).stopped, true);
    });

    test('handler returning false lets the key through', () => {
        register('bold', counter(false).handler, editorScope);
        assert.equal(press('b', { ctrlKey: true }).prevented, false);
    });

    test('editor handler beats page handler on a shared binding', () => {
        setKeybind('italic', 'Mod-s');
        const save = counter();
        const italic = counter();
        register('saveVersion', save.handler);
        register('italic', italic.handler, editorScope);
        press('s', { ctrlKey: true });
        assert.equal(italic.calls.count, 1);
        assert.equal(save.calls.count, 0);
    });

    test('a handler marked first runs before a newer one and hands the key on when it declines', () => {
        const labels = counter(false);
        const language = counter();
        register('goToDefinition', labels.handler, { ...editorScope, first: true });
        register('goToDefinition', language.handler, editorScope);
        assert.equal(press('F12').prevented, true);
        assert.equal(labels.calls.count, 1);
        assert.equal(language.calls.count, 1);
    });

    test('a handler marked first keeps the key when it handles it', () => {
        const labels = counter();
        const language = counter();
        register('goToDefinition', labels.handler, { ...editorScope, first: true });
        register('goToDefinition', language.handler, editorScope);
        press('F12');
        assert.equal(labels.calls.count, 1);
        assert.equal(language.calls.count, 0);
    });

    test('rebinding applies without re-registering', () => {
        const bold = counter();
        register('bold', bold.handler, editorScope);
        setKeybind('bold', 'Mod-k b');
        press('k', { ctrlKey: true });
        press('b');
        assert.equal(bold.calls.count, 1);
        press('b', { ctrlKey: true });
        assert.equal(bold.calls.count, 1);
    });

    test('chord prefix is not swallowed where it cannot complete', () => {
        setKeybind('bold', 'Mod-k b');
        register('bold', counter().handler, editorScope);
        const event = press('k', { ctrlKey: true, target: outside });
        assert.equal(event.prevented, false);
        assert.equal(get(pendingChordStore), null);
    });

    test('pending store shows the prefix', () => {
        setKeybind('bold', 'Mod-k b');
        register('bold', counter().handler, editorScope);
        press('k', { ctrlKey: true });
        assert.equal(get(pendingChordStore), 'Ctrl+K');
        press('b');
        assert.equal(get(pendingChordStore), null);
    });

    test('unmatched chord sets the notice', () => {
        setKeybind('bold', 'Mod-k b');
        register('bold', counter().handler, editorScope);
        press('k', { ctrlKey: true });
        const event = press('x');
        assert.equal(event.prevented, true);
        assert.equal(get(shortcutNoticeStore), 'Ctrl+K X is not a shortcut');
    });

    test('suspended manager does nothing', () => {
        const save = counter();
        register('saveVersion', save.handler);
        const resume = suspendShortcuts();
        press('s', { ctrlKey: true });
        assert.equal(save.calls.count, 0);
        resume();
        press('s', { ctrlKey: true });
        assert.equal(save.calls.count, 1);
    });
});
