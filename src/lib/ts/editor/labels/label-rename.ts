import type { TextEdit } from '../outline-move';
import { canHoldLabels, findLabels, type LabelUse } from './label-search';

export interface LabelFile {
	path: string;
	text: string;
}

export interface LabelPlace {
	path: string;
	offset: number;
}

export interface FileEdits {
	path: string;
	before: string;
	edits: TextEdit[];
}

const PLAIN_KEY = /^[\p{L}\p{N}_](?:[\p{L}\p{N}_\-.:]*[\p{L}\p{N}_-])?$/u;
const ANY_KEY = /^[^\s{}()[\]<>,"'%#\\~]+$/;

function usesOf(files: LabelFile[], key: string): { file: LabelFile; uses: LabelUse[] }[] {
	return files
		.filter((file) => canHoldLabels(file.path))
		.map((file) => ({ file, uses: findLabels(file.text, file.path).filter((use) => use.key === key) }))
		.filter(({ uses }) => uses.length > 0);
}

export function findDefinition(files: LabelFile[], key: string, currentPath: string): LabelPlace | null {
	const places = usesOf(files, key).flatMap(({ file, uses }) =>
		uses.filter((use) => use.isDefinition).map((use) => ({ path: file.path, offset: use.from })),
	);
	return places.find((place) => place.path === currentPath) ?? places[0] ?? null;
}

export function countUses(files: LabelFile[], key: string): { uses: number; files: number } {
	const found = usesOf(files, key);
	return { uses: found.reduce((total, { uses }) => total + uses.length, 0), files: found.length };
}

export function renameProblem(files: LabelFile[], key: string, newKey: string): string | null {
	if (newKey === key) return 'Type a different name.';
	const needsPlainKey = usesOf(files, key).some(({ uses }) => uses.some((use) => use.needsPlainKey));
	if (needsPlainKey && !PLAIN_KEY.test(newKey)) {
		return 'Use letters, numbers, _, -, : and . only, and end with a letter or a number.';
	}
	if (!ANY_KEY.test(newKey)) return 'The name cannot have spaces, brackets, quotes or commas.';
	if (usesOf(files, newKey).length > 0) return `'${newKey}' is already used in ${usesOf(files, newKey)[0].file.path}.`;
	return null;
}

export function renameEdits(files: LabelFile[], key: string, newKey: string): FileEdits[] {
	return usesOf(files, key).map(({ file, uses }) => ({
		path: file.path,
		before: file.text,
		edits: uses.map((use) => ({ from: use.from, to: use.to, insert: newKey })),
	}));
}

export function applyEdits(text: string, edits: TextEdit[]): string {
	return [...edits]
		.sort((first, second) => second.from - first.from)
		.reduce((current, edit) => current.slice(0, edit.from) + edit.insert + current.slice(edit.to), text);
}
