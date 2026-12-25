const TYPST_BIBLIOGRAPHY = /\bbibliography\(\s*(\([^)]*\)|"[^"\n]+")/g;
const LATEX_BIBLIOGRAPHY = /\\(?:bibliography|addbibresource)(?:\[[^\]]*\])?\{([^{}]+)\}/g;

export function bibliographyPaths(text: string, isLatex: boolean): string[] {
	const paths = isLatex
		? [...text.matchAll(LATEX_BIBLIOGRAPHY)].flatMap((match) => match[1].split(',').map((name) => name.trim()))
		: [...text.matchAll(TYPST_BIBLIOGRAPHY)].flatMap((match) => [...match[1].matchAll(/"([^"\n]+)"/g)].map((name) => name[1]));
	const named = paths.filter(Boolean).map((path) => (isLatex && !/\.bib$/i.test(path) ? `${path}.bib` : path));
	return [...new Set(named.map((path) => path.replace(/^\//, '')))];
}
