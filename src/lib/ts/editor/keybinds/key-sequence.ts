import { bareModifier, normalizeKey, strokeFromEvent, type KeyStrokeInput } from './key-format';

export interface KeyInput extends KeyStrokeInput {
    type: string;
    repeat: boolean;
    isComposing: boolean;
    timeStamp: number;
}

export interface ActiveBindings {
    singles: Set<string>;
    chords: Set<string>;
    doubles: Set<string>;
}

export type SequenceResult =
    | { kind: 'none' }
    | { kind: 'pending'; prefix: string }
    | { kind: 'match'; binding: string }
    | { kind: 'unmatched'; sequence: string }
    | { kind: 'swallow' };

export const DOUBLE_TAP_MS = 400;

const modifierFlags: Record<string, keyof KeyStrokeInput> = {
    Control: 'ctrlKey',
    Meta: 'metaKey',
    Alt: 'altKey',
    Shift: 'shiftKey'
};

function otherModifierHeld(input: KeyInput) {
    const own = modifierFlags[input.key];
    return (['ctrlKey', 'metaKey', 'altKey', 'shiftKey'] as const).some((flag) => flag !== own && input[flag]);
}

function hasNoModifiers(input: KeyInput) {
    return !input.ctrlKey && !input.metaKey && !input.altKey && !input.shiftKey;
}

const none: SequenceResult = { kind: 'none' };

/**
 * Turns raw key events into shortcut results: single combos, two-stroke chords
 * and double taps of a bare modifier. Callers pass the bindings that are active
 * for each event, so a chord prefix is only held where the chord can complete.
 */
export class KeySequenceTracker {
    #pending: string | null = null;
    #tap: { modifier: string; phase: 'down' | 'tapped'; at: number } | null = null;

    get pending() {
        return this.#pending;
    }

    reset() {
        this.#pending = null;
        this.#tap = null;
    }

    handle(input: KeyInput, bindings: ActiveBindings): SequenceResult {
        if (input.isComposing || input.key === 'Process') return none;
        if (input.type === 'keyup') return this.#keyUp(input);
        if (input.type !== 'keydown') return none;

        const modifier = bareModifier(input);
        if (modifier) return this.#modifierDown(input, modifier, bindings);

        const typed = strokeFromEvent(input, { plain: true });
        if (typed === null) return none;
        this.#tap = null;
        if (this.#pending !== null) return this.#secondStroke(input, normalizeKey(typed), bindings);

        const stroke = strokeFromEvent(input);
        return stroke === null ? none : this.#firstStroke(input, normalizeKey(stroke), bindings);
    }

    #keyUp(input: KeyInput): SequenceResult {
        const modifier = bareModifier(input);
        if (modifier && this.#tap?.modifier === modifier && this.#tap.phase === 'down') {
            this.#tap = { modifier, phase: 'tapped', at: input.timeStamp };
        }
        return none;
    }

    #modifierDown(input: KeyInput, modifier: string, bindings: ActiveBindings): SequenceResult {
        if (this.#pending !== null || input.repeat) return none;
        const tap = this.#tap;
        const double = `${modifier} ${modifier}`;
        if (tap?.modifier === modifier && tap.phase === 'tapped' && input.timeStamp - tap.at <= DOUBLE_TAP_MS && bindings.doubles.has(double)) {
            this.#tap = null;
            return { kind: 'match', binding: double };
        }
        this.#tap = otherModifierHeld(input) ? null : { modifier, phase: 'down', at: input.timeStamp };
        return none;
    }

    #firstStroke(input: KeyInput, stroke: string, bindings: ActiveBindings): SequenceResult {
        const startsChord = [...bindings.chords].some((chord) => chord.startsWith(`${stroke} `));
        if (startsChord) {
            if (input.repeat) return { kind: 'swallow' };
            this.#pending = stroke;
            return { kind: 'pending', prefix: stroke };
        }
        return bindings.singles.has(stroke) ? { kind: 'match', binding: stroke } : none;
    }

    #secondStroke(input: KeyInput, stroke: string, bindings: ActiveBindings): SequenceResult {
        if (input.repeat) return { kind: 'swallow' };
        const prefix = this.#pending;
        this.#pending = null;
        if (input.key === 'Escape' && hasNoModifiers(input)) return { kind: 'swallow' };
        const sequence = `${prefix} ${stroke}`;
        return bindings.chords.has(sequence) ? { kind: 'match', binding: sequence } : { kind: 'unmatched', sequence };
    }
}
