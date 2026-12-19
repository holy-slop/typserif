export const isMac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.platform);

export type KeyStrokeInput = Pick<KeyboardEvent, 'key' | 'code' | 'ctrlKey' | 'metaKey' | 'altKey' | 'shiftKey'>;
export type BindingShape = 'single' | 'chord' | 'double';
type BareModifier = 'Mod' | 'Ctrl' | 'Alt' | 'Shift';

const modifierKeys = ['Control', 'Shift', 'Alt', 'Meta', 'AltGraph', 'CapsLock'];
const modifierOrder = ['Mod', 'Ctrl', 'Alt', 'Shift'];
const commandModifiers = ['Mod', 'Ctrl', 'Alt'];

const modifierLabels: Record<string, string> = {
    Mod: isMac ? 'Cmd' : 'Ctrl',
    Ctrl: 'Ctrl',
    Alt: isMac ? 'Option' : 'Alt',
    Shift: 'Shift'
};

export const doubleBindings = ['Mod Mod', 'Alt Alt', 'Shift Shift', ...(isMac ? ['Ctrl Ctrl'] : [])];

function splitStroke(stroke: string) {
    const parts = stroke.split(/-(?!$)/);
    let keyName = parts.pop() ?? '';
    if (parts.length === 0 && keyName === 'Ctrl' && !isMac) keyName = 'Mod';
    const modifiers = parts.map((part) => (part === 'Ctrl' && !isMac ? 'Mod' : part));
    return { modifiers: [...new Set(modifiers)], keyName };
}

function isBareModifierStroke(stroke: string) {
    const { modifiers, keyName } = splitStroke(stroke);
    return modifiers.length === 0 && modifierOrder.includes(keyName);
}

function isFunctionKey(keyName: string) {
    return /^F([1-9]|1\d|2[0-4])$/.test(keyName);
}

function hasCommandModifier(stroke: string) {
    return splitStroke(stroke).modifiers.some((modifier) => commandModifiers.includes(modifier));
}

function normalizeStroke(stroke: string) {
    const { modifiers, keyName } = splitStroke(stroke);
    const sorted = modifierOrder.filter((modifier) => modifiers.includes(modifier));
    return [...sorted, keyName.length === 1 ? keyName.toLowerCase() : keyName].join('-');
}

export function splitBinding(binding: string) {
    return binding.split(' ').filter(Boolean);
}

export function normalizeKey(binding: string) {
    if (!binding) return '';
    return splitBinding(binding).map(normalizeStroke).join(' ');
}

export function canStartChord(stroke: string) {
    return Boolean(stroke) && !isBareModifierStroke(stroke) && hasCommandModifier(stroke);
}

function isValidSingle(stroke: string) {
    return !isBareModifierStroke(stroke) && (hasCommandModifier(stroke) || isFunctionKey(splitStroke(stroke).keyName));
}

export function bindingShape(binding: string): BindingShape | null {
    const strokes = splitBinding(normalizeKey(binding));
    if (strokes.length === 1) return isValidSingle(strokes[0]) ? 'single' : null;
    if (strokes.length !== 2) return null;
    const [first, second] = strokes;
    if (first === second && doubleBindings.includes(`${first} ${second}`)) return 'double';
    if (canStartChord(first) && splitStroke(second).keyName && !isBareModifierStroke(second)) return 'chord';
    return null;
}

/** Characters of the punctuation keys on a US layout, without and with Shift. */
const punctuationKeys: Record<string, [string, string]> = {
    Minus: ['-', '_'],
    Equal: ['=', '+'],
    BracketLeft: ['[', '{'],
    BracketRight: [']', '}'],
    Backslash: ['\\', '|'],
    Semicolon: [';', ':'],
    Quote: ["'", '"'],
    Backquote: ['`', '~'],
    Comma: [',', '<'],
    Period: ['.', '>'],
    Slash: ['/', '?']
};

const shiftedDigits = ')!@#$%^&*(';

/** Option on a Mac types special characters (Option+; gives …), so for those the key is read from its position. */
function keyNameFromEvent(event: KeyStrokeInput) {
    if (event.key === ' ') return 'Space';
    const typedSpecialCharacter = event.altKey && isMac && !/^[\x21-\x7e]$/.test(event.key);
    if (typedSpecialCharacter && event.code.startsWith('Key')) return event.code.slice(3).toLowerCase();
    if (typedSpecialCharacter && event.code.startsWith('Digit')) {
        const digit = event.code.slice(5);
        return event.shiftKey ? shiftedDigits[Number(digit)] : digit;
    }
    if (typedSpecialCharacter && punctuationKeys[event.code]) return punctuationKeys[event.code][event.shiftKey ? 1 : 0];
    return event.key.length === 1 ? event.key.toLowerCase() : event.key;
}

function isShiftedSymbol(keyName: string) {
    return keyName.length === 1 && !/[a-z0-9]/.test(keyName);
}

export function strokeFromEvent(event: KeyStrokeInput, { plain = false }: { plain?: boolean } = {}) {
    if (modifierKeys.includes(event.key)) return null;

    const modifiers: string[] = [];
    if (isMac ? event.metaKey : event.ctrlKey) modifiers.push('Mod');
    if (isMac && event.ctrlKey) modifiers.push('Ctrl');
    if (event.altKey) modifiers.push('Alt');

    const keyName = keyNameFromEvent(event);
    if (event.shiftKey && !isShiftedSymbol(keyName)) modifiers.push('Shift');

    const hasCommand = modifiers.some((modifier) => modifier !== 'Shift');
    if (!plain && !hasCommand && !isFunctionKey(keyName)) return null;

    return [...modifiers, keyName].join('-');
}

export function keyFromEvent(event: KeyStrokeInput) {
    return strokeFromEvent(event);
}

export function bareModifier(event: Pick<KeyboardEvent, 'key'>): BareModifier | null {
    if (event.key === 'Control') return isMac ? 'Ctrl' : 'Mod';
    if (event.key === 'Meta') return isMac ? 'Mod' : null;
    if (event.key === 'Alt') return 'Alt';
    if (event.key === 'Shift') return 'Shift';
    return null;
}

function strokeLabels(stroke: string) {
    const { modifiers, keyName } = splitStroke(stroke);
    if (modifiers.length === 0 && modifierLabels[keyName]) return [modifierLabels[keyName]];
    const sorted = modifierOrder.filter((modifier) => modifiers.includes(modifier));
    const keyLabel = keyName === 'Space' ? 'Space' : keyName.length === 1 ? keyName.toUpperCase() : keyName;
    return [...sorted.map((modifier) => modifierLabels[modifier]), keyLabel];
}

export function keyLabels(binding: string) {
    return splitBinding(binding).map(strokeLabels);
}

export function shortcutText(binding: string) {
    return keyLabels(binding)
        .map((labels) => labels.join('+'))
        .join(' ');
}

export const editShortcuts = {
    cut: 'Mod-x',
    copy: 'Mod-c',
    paste: 'Mod-v'
};
