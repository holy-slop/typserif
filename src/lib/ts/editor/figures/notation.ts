import { escapeLatexText, escapeTypstText, latexTableFigure, typstFigure } from '../captions';

export type MathSyntax = 'typst' | 'latex';

export interface NotationSymbol {
	code: string;
	uses: number;
	meaning: string;
}

const GREEK = 'alpha|beta|gamma|delta|epsilon|varepsilon|zeta|eta|theta|vartheta|iota|kappa|lambda|mu|nu|xi|omicron|pi|rho|sigma|tau|upsilon|phi|varphi|chi|psi|omega';
const CAPITAL_GREEK = 'Gamma|Delta|Theta|Lambda|Xi|Pi|Sigma|Upsilon|Phi|Psi|Omega';
const TYPST_MODIFIED_GREEK = 'epsilon\\.alt|theta\\.alt|phi\\.alt|rho\\.alt|sigma\\.alt|pi\\.alt|kappa\\.alt|beta\\.alt';
const TYPST_SETS = 'NN|ZZ|QQ|RR|CC|EE|PP|ell|nabla';
const TYPST_STYLES = 'bold|cal|bb|frak|upright|sans|hat|tilde|macron|overline|arrow|dot|vec';
const LATEX_STYLES = 'mathbf|boldsymbol|bm|mathcal|mathbb|mathfrak|mathsf|hat|widehat|tilde|widetilde|bar|overline|vec|dot';

const TYPST_NAME = `(?:${TYPST_MODIFIED_GREEK}|${GREEK}|${CAPITAL_GREEK}|${TYPST_SETS}|[\\p{L}])`;
const LATEX_NAME = `(?:\\\\(?:${GREEK}|${CAPITAL_GREEK}|ell|nabla)(?![a-zA-Z])|[a-zA-Z])`;

const TYPST_SYMBOL = new RegExp(
	`(?<![\\p{L}\\p{N}_.#"])(?:(?:${TYPST_STYLES})\\(${TYPST_NAME}\\)|${TYPST_NAME})(?![\\p{L}\\p{N}]|\\.[a-z])(?:_("[^"]*"|\\([^()]*\\)|[\\p{L}\\p{N}]+))?`,
	'gu',
);
const LATEX_SYMBOL = new RegExp(
	`(?<![\\\\a-zA-Z])(?:\\\\(?:${LATEX_STYLES})\\{${LATEX_NAME}\\}|${LATEX_NAME})(?:_(\\{(?:[^{}]|\\{[^{}]*\\})*\\}|[a-zA-Z0-9]))?`,
	'g',
);

const TYPST_HIDDEN = /```[\s\S]*?(?:```|$)|`[^`\n]*`|(?<!:)\/\/[^\n]*|\/\*[\s\S]*?(?:\*\/|$)|\\\$/g;
const TYPST_STRING = /(?<!_)"[^"]*"/g;
const LATEX_HIDDEN = /\\begin\{(verbatim|lstlisting|minted)\*?\}[\s\S]*?\\end\{\1\*?\}|(?<!\\)%[^\n]*|\\\$/g;
const LATEX_MATH = /\$\$([\s\S]*?)\$\$|\$([^$]*)\$|\\\(([\s\S]*?)\\\)|\\\[([\s\S]*?)\\\]|\\begin\{((?:equation|align|gather|multline|eqnarray)\*?)\}([\s\S]*?)\\end\{\5\}/g;
const LATEX_TEXT = /(?<!_\{?)\\(?:text|mathrm|operatorname|label|ref|eqref|tag|begin|end)\*?\{[^{}]*\}/g;

const MEANING = /^\s*(?:is|are|be|denotes?|represents?|stands? for)\s+(?:the\s+|an?\s+)?([^.,;:$\n]{3,60}?)(?=\s*(?:[.,;:$\n]|$|\band\b|\bwhich\b|\bthat\b))/;

interface MathPart {
	math: string;
	after: string;
}

function typstMath(text: string): MathPart[] {
	const visible = text.replace(TYPST_HIDDEN, ' ');
	return [...visible.matchAll(/\$([^$]*)\$/g)].map((match) => ({
		math: match[1],
		after: visible.slice(match.index + match[0].length, match.index + match[0].length + 100),
	}));
}

function latexMath(text: string): MathPart[] {
	const visible = text.replace(LATEX_HIDDEN, ' ');
	return [...visible.matchAll(LATEX_MATH)].map((match) => ({
		math: (match[1] ?? match[2] ?? match[3] ?? match[4] ?? match[6] ?? '').replace(LATEX_TEXT, ' '),
		after: visible.slice(match.index + match[0].length, match.index + match[0].length + 100),
	}));
}

function isName(subscript: string): boolean {
	const content = subscript.replace(/[{}()"\\]|text|mathrm/g, '').trim();
	return /^\d+$/.test(content) || /^[\p{L}]{2,}$/u.test(content);
}

function symbolsIn(math: string, syntax: MathSyntax): string[] {
	const visible = syntax === 'typst' ? math.replace(TYPST_STRING, ' ') : math;
	return [...visible.matchAll(syntax === 'typst' ? TYPST_SYMBOL : LATEX_SYMBOL)].map((match) => {
		const subscript = match[1];
		if (!subscript) return match[0];
		return isName(subscript) ? match[0] : match[0].slice(0, match[0].length - subscript.length - 1);
	});
}

export function findSymbols(texts: string[], syntax: MathSyntax): NotationSymbol[] {
	const found = new Map<string, NotationSymbol>();
	for (const { math, after } of texts.flatMap(syntax === 'typst' ? typstMath : latexMath)) {
		const symbols = symbolsIn(math, syntax);
		for (const code of symbols) {
			const symbol = found.get(code) ?? { code, uses: 0, meaning: '' };
			symbol.uses += 1;
			found.set(code, symbol);
		}
		const described = symbols.length === 1 ? found.get(symbols[0]) : undefined;
		const isAlone = math.trim().startsWith(symbols[0] ?? ' ') && !/[=<>+]/.test(math);
		if (described && isAlone && !described.meaning) described.meaning = after.match(MEANING)?.[1].trim() ?? '';
	}
	return [...found.values()];
}

function sentenceCase(text: string): string {
	return text.charAt(0).toUpperCase() + text.slice(1);
}

export function buildNotationTable(symbols: NotationSymbol[], syntax: MathSyntax, caption: string): string {
	const rows = symbols.map(({ code, meaning }) => ({ code, meaning: sentenceCase(meaning.trim()) }));
	if (syntax === 'latex') {
		const lines = rows.map(({ code, meaning }) => `  $${code}$ & ${escapeLatexText(meaning)} \\\\`);
		const table = ['\\begin{tabular}{ll}', '  \\textbf{Symbol} & \\textbf{Meaning} \\\\', '  \\hline', ...lines, '\\end{tabular}'].join('\n');
		return caption.trim() ? latexTableFigure(table, caption.trim()) : table;
	}
	const lines = rows.map(({ code, meaning }) => `  [$${code}$], [${escapeTypstText(meaning)}],`);
	const table = ['#table(', '  columns: 2,', '  align: left,', '  stroke: none,', '  table.header([*Symbol*], [*Meaning*]),', '  table.hline(),', ...lines, ')'].join('\n');
	return caption.trim() ? typstFigure(table, caption.trim()) : table;
}
