import { bareModifier, canStartChord, doubleBindings, normalizeKey, strokeFromEvent } from './key-format';
import { KeySequenceTracker, type KeyInput } from './key-sequence';

export const CHORD_WAIT_MS = 1500;

export type RecorderResult =
    | { kind: 'ignore' }
    | { kind: 'cancel' }
    | { kind: 'clear' }
    | { kind: 'waiting'; binding: string }
    | { kind: 'commit'; binding: string };

const ignore: RecorderResult = { kind: 'ignore' };
const doubles = { singles: new Set<string>(), chords: new Set<string>(), doubles: new Set(doubleBindings) };

function withoutModifiers(input: KeyInput) {
    return !input.ctrlKey && !input.metaKey && !input.altKey && !input.shiftKey;
}

/**
 * Turns the keys pressed while recording a shortcut into a binding. After a first
 * stroke that can start a chord it reports `waiting`: the caller commits `first`
 * when no second key follows within CHORD_WAIT_MS.
 */
export class BindingRecorder {
    #first: string | null = null;
    #taps = new KeySequenceTracker();

    get first() {
        return this.#first;
    }

    handle(input: KeyInput): RecorderResult {
        return this.#first === null ? this.#firstStroke(input) : this.#secondStroke(input);
    }

    #firstStroke(input: KeyInput): RecorderResult {
        if (input.type === 'keydown' && withoutModifiers(input)) {
            if (input.key === 'Escape') return { kind: 'cancel' };
            if (input.key === 'Backspace' || input.key === 'Delete') return { kind: 'clear' };
        }
        const double = this.#taps.handle(input, doubles);
        if (double.kind === 'match') return { kind: 'commit', binding: double.binding };
        if (input.type !== 'keydown') return ignore;

        const stroke = strokeFromEvent(input);
        if (stroke === null) return ignore;
        const binding = normalizeKey(stroke);
        if (!canStartChord(binding)) return { kind: 'commit', binding };
        this.#first = binding;
        return { kind: 'waiting', binding };
    }

    #secondStroke(input: KeyInput): RecorderResult {
        if (input.type !== 'keydown' || bareModifier(input)) return ignore;
        if (input.key === 'Escape' && withoutModifiers(input)) return { kind: 'commit', binding: this.#first! };
        const stroke = strokeFromEvent(input, { plain: true });
        if (stroke === null) return ignore;
        return { kind: 'commit', binding: `${this.#first} ${normalizeKey(stroke)}` };
    }
}
