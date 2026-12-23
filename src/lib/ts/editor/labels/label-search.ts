export interface LabelUse {
	key: string;
	from: number;
	to: number;
	isDefinition: boolean;
	needsPlainKey: boolean;
}

interface Pattern {
	expression: RegExp;
	isDefinition: boolean | ((before: string) => boolean);
	isList?: boolean;
	needsPlainKey?: boolean;
}

const TYPST_KEY = '[\\p{L}\\p{N}_][\\p{L}\\p{N}_\\-.:]*';
const CONTEXT_LENGTH = 40;

function isPlacedLabel(before: string): boolean {
	return !/(?:[(,]|\bshow)\s*$/.test(before);
}

const TYPST_PATTERNS: Pattern[] = [
	{ expression: new RegExp(`(<)(${TYPST_KEY})>`, 'gu'), isDefinition: isPlacedLabel, needsPlainKey: true },
	{ expression: new RegExp(`(@)(${TYPST_KEY})(?![\\p{L}\\p{N}_\\-.:/])`, 'gu'), isDefinition: false, needsPlainKey: true },
	{ expression: /(\blabel\(\s*")([^"\n]+)"\s*\)/g, isDefinition: (before) => isPlacedLabel(before.replace(/#$/, '')) },
];

const LATEX_PATTERNS: Pattern[] = [
	{ expression: /(\\label\{)([^{}\n]+)\}/g, isDefinition: true },
	{ expression: /(\\bibitem(?:\[[^\]]*\])?\{)([^{}\n]+)\}/g, isDefinition: true },
	{ expression: /(\\hyperref\[)([^\]\n]+)\]/g, isDefinition: false },
	{
		expression: /(\\(?!href\b|hyperref\b)(?:[a-zA-Z]*ref|[a-zA-Z]*cite[a-zA-Z]*)\*?(?:\[[^\]]*\])*\{)([^{}]+)\}/g,
		isDefinition: false,
		isList: true,
	},
];

const BIBTEX_PATTERNS: Pattern[] = [
	{ expression: /(@(?!comment\b|string\b|preamble\b)[a-zA-Z]+\s*[{(]\s*)([^\s,{}()]+)\s*,/gi, isDefinition: true },
	{ expression: /(\b(?:crossref|xdata)\s*=\s*[{"])([^{}"]+)[}"]/gi, isDefinition: false, isList: true },
];

const YAML_PATTERNS: Pattern[] = [{ expression: /(^)([^\s#:'"-][^\s:]*):[ \t]*$/gm, isDefinition: true }];

const TYPST_HIDDEN = /```[\s\S]*?(?:```|$)|`[^`\n]*`|(?<!:)\/\/[^\n]*|\/\*[\s\S]*?(?:\*\/|$)/g;
const LATEX_HIDDEN = /\\begin\{(verbatim|lstlisting|minted)\*?\}[\s\S]*?\\end\{\1\*?\}|(?<!\\)%[^\n]*/g;

const LABEL_FILES = /\.(typ|tex|bib|ya?ml)$/i;

export function canHoldLabels(path: string): boolean {
	return LABEL_FILES.test(path);
}

function blank(text: string): string {
	return text.replace(/[^\n]/g, ' ');
}

function readable(text: string, path: string): { text: string; patterns: Pattern[] } {
	const lower = path.toLowerCase();
	if (lower.endsWith('.typ')) return { text: text.replace(TYPST_HIDDEN, blank), patterns: TYPST_PATTERNS };
	if (lower.endsWith('.tex')) return { text: text.replace(LATEX_HIDDEN, blank), patterns: LATEX_PATTERNS };
	if (lower.endsWith('.bib')) return { text, patterns: BIBTEX_PATTERNS };
	if (canHoldLabels(path)) return { text, patterns: YAML_PATTERNS };
	return { text, patterns: [] };
}

function trimmedKeys(keys: string, start: number, isList: boolean): { key: string; from: number }[] {
	const parts = isList ? keys.split(',') : [keys];
	const found: { key: string; from: number }[] = [];
	let offset = start;
	for (const part of parts) {
		const key = part.trim();
		if (key) found.push({ key, from: offset + part.indexOf(key) });
		offset += part.length + 1;
	}
	return found;
}

export function findLabels(source: string, path: string): LabelUse[] {
	const { text, patterns } = readable(source, path);
	const uses: LabelUse[] = [];
	for (const { expression, isDefinition, isList = false, needsPlainKey = false } of patterns) {
		for (const match of text.matchAll(expression)) {
			const [, opening, keys] = match;
			const before = text.slice(Math.max(0, match.index - CONTEXT_LENGTH), match.index);
			const defines = typeof isDefinition === 'function' ? isDefinition(before) : isDefinition;
			for (const { key, from } of trimmedKeys(keys, match.index + opening.length, isList)) {
				const name = opening === '@' ? key.replace(/[.:]+$/, '') : key;
				uses.push({ key: name, from, to: from + name.length, isDefinition: defines, needsPlainKey });
			}
		}
	}
	return uses.sort((first, second) => first.from - second.from);
}

export function labelAt(text: string, path: string, offset: number): LabelUse | null {
	return findLabels(text, path).find((use) => offset >= use.from - 1 && offset <= use.to) ?? null;
}
