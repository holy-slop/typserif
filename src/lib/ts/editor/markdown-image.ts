const SPECIAL_IN_PATH = /[\s%?#<>\\]/g;

function linkPath(path: string) {
	return path.replace(SPECIAL_IN_PATH, encodeURIComponent).replace(/\(/g, '%28').replace(/\)/g, '%29');
}

function nameWithoutEnding(path: string) {
	return (path.split('/').pop() ?? path).replace(/\.[^.]+$/, '');
}

function escapeDescription(description: string) {
	return description.replace(/[[\]\\]/g, '\\$&');
}

export function markdownImage(path: string) {
	return `![${escapeDescription(nameWithoutEnding(path))}](${linkPath(path)})`;
}

export function withDescription(imageCode: string, description: string) {
	return `![${escapeDescription(description)}]${imageCode.slice(imageCode.lastIndexOf('('))}`;
}
