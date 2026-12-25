import { get, writable } from 'svelte/store';
import { keybindActions, type KeybindActionId } from './keybind-actions';
import { keybindsStore } from './keybinds-store';
import { bindingShape, normalizeKey, shortcutText } from './key-format';
import { KeySequenceTracker, type ActiveBindings } from './key-sequence';

export type ShortcutHandler = (event: KeyboardEvent) => boolean;

/**
 * `within` limits a handler to key events whose target is inside the returned element. `first` tries the handler before
 * others for the same key in the same scope, so it can handle the key when it applies and hand it on otherwise.
 */
export interface ShortcutScope {
    within?: () => Element | null;
    first?: boolean;
}

interface Registration {
    id: KeybindActionId;
    handler: ShortcutHandler;
    scope: ShortcutScope;
    order: number;
}

const NOTICE_MS = 2000;

const registrations = new Set<Registration>();
const tracker = new KeySequenceTracker();
const pending = writable<string | null>(null);
const notice = writable<string | null>(null);
let registrationCount = 0;
let suspended = 0;
let noticeTimer: ReturnType<typeof setTimeout> | undefined;
let listening = false;

export const pendingChordStore = { subscribe: pending.subscribe };
export const shortcutNoticeStore = { subscribe: notice.subscribe };

const actionOrder = new Map(keybindActions.map((action, index) => [action.id, index]));

function isActive(registration: Registration, target: EventTarget | null) {
    const { within } = registration.scope;
    if (!within) return true;
    return Boolean(within()?.contains(target as Node | null));
}

function activeBindings(active: Registration[]): ActiveBindings {
    const keybinds = get(keybindsStore);
    const bindings: ActiveBindings = { singles: new Set(), chords: new Set(), doubles: new Set() };
    for (const registration of active) {
        const key = normalizeKey(keybinds[registration.id]);
        const shape = bindingShape(key);
        if (shape === 'single') bindings.singles.add(key);
        if (shape === 'chord') bindings.chords.add(key);
        if (shape === 'double') bindings.doubles.add(key);
    }
    return bindings;
}

function byPrecedence(a: Registration, b: Registration) {
    const scopeA = a.scope.within ? 0 : 1;
    const scopeB = b.scope.within ? 0 : 1;
    if (scopeA !== scopeB) return scopeA - scopeB;
    const firstA = a.scope.first ? 0 : 1;
    const firstB = b.scope.first ? 0 : 1;
    if (firstA !== firstB) return firstA - firstB;
    const actionA = actionOrder.get(a.id) ?? 0;
    const actionB = actionOrder.get(b.id) ?? 0;
    if (actionA !== actionB) return actionA - actionB;
    return b.order - a.order;
}

function showNotice(text: string) {
    clearTimeout(noticeTimer);
    notice.set(text);
    noticeTimer = setTimeout(() => notice.set(null), NOTICE_MS);
}

function consume(event: KeyboardEvent) {
    event.preventDefault();
    event.stopPropagation();
}

function resetSequence() {
    tracker.reset();
    pending.set(null);
}

/** Runs the shortcut, if any, that this key event completes. Exported for tests; the window listener calls it. */
export function handleShortcutEvent(event: KeyboardEvent) {
    if (suspended > 0) return;
    const active = [...registrations].filter((registration) => isActive(registration, event.target));
    const result = tracker.handle(event, activeBindings(active));
    pending.set(tracker.pending === null ? null : shortcutText(tracker.pending));

    if (result.kind === 'pending' || result.kind === 'swallow') {
        consume(event);
    } else if (result.kind === 'unmatched') {
        consume(event);
        showNotice(`${shortcutText(result.sequence)} is not a shortcut`);
    } else if (result.kind === 'match') {
        const keybinds = get(keybindsStore);
        const candidates = active.filter((registration) => normalizeKey(keybinds[registration.id]) === result.binding).sort(byPrecedence);
        const handledBy = candidates.find((registration) => registration.handler(event));
        // Editor shortcuts only prevent default: CodeMirror then skips the key, while listeners on the
        // editor, such as the one that stops following a collaborator, still see it.
        if (handledBy?.scope.within) event.preventDefault();
        else if (handledBy) consume(event);
    }
}

function listen(on: boolean) {
    if (typeof window === 'undefined' || listening === on) return;
    listening = on;
    const method = on ? window.addEventListener : window.removeEventListener;
    method.call(window, 'keydown', handleShortcutEvent as EventListener, { capture: true });
    method.call(window, 'keyup', handleShortcutEvent as EventListener, { capture: true });
    method.call(window, 'mousedown', resetSequence, { capture: true });
    method.call(window, 'blur', resetSequence);
}

/** Registers a handler for an action. Returns a function that removes it again. */
export function registerShortcut(id: KeybindActionId, handler: ShortcutHandler, scope: ShortcutScope = {}) {
    const registration: Registration = { id, handler, scope, order: registrationCount++ };
    registrations.add(registration);
    listen(true);
    return () => {
        registrations.delete(registration);
        if (registrations.size > 0) return;
        listen(false);
        resetSequence();
    };
}

/** Stops shortcuts from running, for example while a new binding is being recorded. Returns the resume function. */
export function suspendShortcuts() {
    suspended += 1;
    resetSequence();
    let resumed = false;
    return () => {
        if (resumed) return;
        resumed = true;
        suspended -= 1;
    };
}
