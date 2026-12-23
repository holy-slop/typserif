import { formatCsv } from './csv';
import { isExcelName } from './data-file';
import { readWorkbook } from './workbook';

export interface DataFileStore {
	place: string;
	list: () => Promise<string[]>;
	read: (path: string) => Promise<Uint8Array>;
	write: (path: string, text: string) => Promise<void>;
	addFile: () => Promise<string | null>;
	attach?: (path: string) => Promise<void>;
}

export function linkedCopyPath(workbookPath: string, sheetName: string) {
	return `${workbookPath}.${sheetName.replace(/[\\/:*?"<>|#%]/g, '-').trim()}.csv`;
}

export function hasLinkedCopies(paths: string[]) {
	return paths.some((path) => /\.(xlsx|xlsm)\.[^/]+\.csv$/i.test(path));
}

async function writeIfChanged(store: DataFileStore, path: string, text: string, exists: boolean): Promise<boolean> {
	if (exists && new TextDecoder().decode(await store.read(path)) === text) return false;
	await store.write(path, text);
	return true;
}

export async function saveLinkedCopy(store: DataFileStore, workbookPath: string, sheetName: string, rows: string[][]): Promise<string> {
	const path = linkedCopyPath(workbookPath, sheetName);
	await writeIfChanged(store, path, formatCsv(rows), (await store.list()).includes(path));
	return path;
}

export async function refreshLinkedCopies(store: DataFileStore): Promise<string[]> {
	const paths = await store.list();
	const updated: string[] = [];
	for (const workbookPath of paths.filter(isExcelName)) {
		const copies = new Set(paths.filter((path) => path.startsWith(`${workbookPath}.`) && path.endsWith('.csv')));
		if (copies.size === 0) continue;
		for (const { name, rows } of await readWorkbook(await store.read(workbookPath))) {
			const path = linkedCopyPath(workbookPath, name);
			if (!copies.has(path) || rows.length === 0) continue;
			if (await writeIfChanged(store, path, formatCsv(rows), true)) updated.push(path);
		}
	}
	return updated;
}
