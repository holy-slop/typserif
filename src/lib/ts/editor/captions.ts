const TYPST_SPECIAL_CHARACTERS = /[\\#[\]*_$`<>@~/]/g;
const TYPST_LINE_MARKER = /^[=+-]/;
const LATEX_SPECIAL_CHARACTERS = /[\\{}$&#%_~^]/g;

const LATEX_REPLACEMENTS: Record<string, string> = {
    '\\': '\\textbackslash{}',
    '~': '\\textasciitilde{}',
    '^': '\\textasciicircum{}'
};

export function escapeTypstText(text: string) {
    return text.replace(TYPST_SPECIAL_CHARACTERS, '\\$&').replace(TYPST_LINE_MARKER, '\\$&');
}

export function escapeLatexText(text: string) {
    return text.replace(LATEX_SPECIAL_CHARACTERS, (character) => LATEX_REPLACEMENTS[character] ?? `\\${character}`);
}

export function typstFigure(code: string, caption: string) {
    const body = code.replace(/^#/, '').replace(/\n/g, '\n  ');
    return `#figure(\n  ${body},\n  caption: [${escapeTypstText(caption)}],\n)`;
}

export function latexFigure(code: string, caption: string) {
    return `\\begin{figure}[htbp]\n  \\centering\n  ${code}\n  \\caption{${escapeLatexText(caption)}}\n\\end{figure}`;
}

export function latexTableFigure(code: string, caption: string) {
    return `\\begin{table}[htbp]\n  \\centering\n  \\caption{${escapeLatexText(caption)}}\n  ${code}\n\\end{table}`;
}
