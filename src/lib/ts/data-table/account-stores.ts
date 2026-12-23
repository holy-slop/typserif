import { replaceFileData } from '../drive/item-info';
import { uploadDocumentFile } from '../editor/document-uploads';
import { freePath } from '../editor/image-library';
import { DATA_FILE_ENDINGS, isDataName } from './data-file';
import type { DataFileStore } from './linked-copies';

interface StoredFile {
	id: string;
	path: string;
}

function chooseDataFile(): Promise<File | null> {
	return new Promise((resolve) => {
		const input = document.createElement('input');
		input.type = 'file';
		input.accept = DATA_FILE_ENDINGS.map((ending) => `.${ending}`).join(',');
		input.onchange = () => resolve(input.files?.[0] ?? null);
		input.oncancel = () => resolve(null);
		input.click();
	});
}

async function checked(response: Response, problem: string): Promise<Response> {
	if (!response.ok) throw new Error((await response.text()) || problem);
	return response;
}

function csvFile(path: string, text: string) {
	return new File([text], path.split('/').pop() ?? path, { type: 'text/csv' });
}

function fileNamed(files: StoredFile[], path: string): StoredFile {
	const file = files.find((candidate) => candidate.path === path);
	if (!file) throw new Error(`${path} no longer exists.`);
	return file;
}

async function readBytes(url: string) {
	const response = await checked(await fetch(url, { cache: 'no-cache' }), 'The file could not be read.');
	return new Uint8Array(await response.arrayBuffer());
}

export function projectDataFiles(projectId: string, onFilesChanged: () => void): DataFileStore {
	const filesUrl = `/api/projects/${projectId}/files`;

	async function files(): Promise<StoredFile[]> {
		const stored: StoredFile[] = await (await checked(await fetch(filesUrl), 'The project files could not be loaded.')).json();
		return stored.filter((file) => isDataName(file.path));
	}

	async function upload(file: File, path: string) {
		const form = new FormData();
		const parts = path.split('/');
		const name = parts.pop() ?? path;
		if (parts.length > 0) form.append('folder', parts.join('/'));
		form.append('file', file, name);
		await checked(await fetch(`${filesUrl}/upload`, { method: 'POST', body: form }), 'The file could not be saved.');
		onFilesChanged();
	}

	return {
		place: 'this project',
		list: async () => (await files()).map((file) => file.path),
		read: async (path) => readBytes(`${filesUrl}/${fileNamed(await files(), path).id}`),
		write: (path, text) => upload(csvFile(path, text), path),
		async addFile() {
			const file = await chooseDataFile();
			if (!file) return null;
			const path = freePath(file.name, new Set((await files()).map((stored) => stored.path)));
			await upload(file, path);
			return path;
		}
	};
}

export function documentDataFiles(documentId: string): DataFileStore {
	const filesUrl = `/api/docs/${documentId}/files`;

	async function files(): Promise<StoredFile[]> {
		const stored: { id: string; name: string }[] = await (await checked(await fetch(filesUrl), 'Your files could not be loaded.')).json();
		return stored.filter((file) => isDataName(file.name)).map((file) => ({ id: file.id, path: file.name }));
	}

	async function upload(file: File) {
		if (!(await uploadDocumentFile(documentId, file))) throw new Error('The file could not be saved.');
	}

	return {
		place: 'this document',
		list: async () => [...new Set((await files()).map((file) => file.path))],
		read: async (path) => readBytes(`${filesUrl}/${fileNamed(await files(), path).id}`),
		async write(path, text) {
			const existing = (await files()).find((file) => file.path === path);
			if (existing) await replaceFileData(existing.id, csvFile(path, text));
			else await upload(csvFile(path, text));
		},
		async attach(path) {
			await checked(await fetch(`${filesUrl}/${fileNamed(await files(), path).id}/attach`, { method: 'POST' }), 'The file could not be shared with this document.');
		},
		async addFile() {
			const file = await chooseDataFile();
			if (!file) return null;
			const name = freePath(file.name, new Set((await files()).map((stored) => stored.path)));
			await upload(new File([file], name, { type: file.type }));
			return name;
		}
	};
}
