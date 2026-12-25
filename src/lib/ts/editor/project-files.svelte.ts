import { get } from 'svelte/store';
import { closeFile, getOpenFile, openFile, renameOpenFile } from '#lib/ts/collab/yjs-project';
import { isPlaceholder, placeholderPath, type ProjectFile } from '#lib/ts/drive/project-tree';
import { conflictingUploads, keepBothName, uploadPath } from '#lib/ts/drive/project-uploads';
import { forgetPosition } from './positions';
import { noteFileOpened } from './recent-files';
import { editorSettingsStore } from './settings';
import { loadTabs, tabAfterClosing } from './tabs';

interface ProjectEvents {
	textChanged: () => void;
	filesChanged: () => void;
	uploaded: () => void;
}

function jsonRequest(method: string, body: unknown): RequestInit {
	return { method, headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) };
}

interface PendingUpload {
	files: File[];
	folder: string;
	conflicts: string[];
}

export class ProjectFiles {
	files = $state<ProjectFile[]>([]);
	/** An upload waiting for the user to choose whether files named like existing ones replace them or are kept beside them. */
	pendingUpload = $state<PendingUpload | null>(null);
	entrypoint = $state('main.typ');
	activeId = $state('');
	previewId = $state('');
	tabs = $state<string[]>([]);
	private address: string;

	constructor(
		readonly projectId: string,
		private events: ProjectEvents
	) {
		this.address = `/api/projects/${projectId}`;
	}

	positionKey(fileId: string) {
		return `${this.projectId}:${fileId}`;
	}

	inFolder(folder: string) {
		return this.files.filter((file) => file.path.startsWith(`${folder}/`));
	}

	load = async (): Promise<boolean> => {
		const response = await fetch(`${this.address}/files`);
		if (!response.ok) return false;
		this.files = await response.json();

		const editable = this.files.filter((file) => file.kind === 'text' && !isPlaceholder(file.path));
		editable.forEach((file) => this.connect(file));
		if (!this.activeId) this.restoreTabs(editable);
		return true;
	};

	private connect(file: ProjectFile) {
		if (getOpenFile(file.id)) return;
		openFile(file.id, file.path).text.observe(this.events.textChanged);
	}

	private restoreTabs(editable: ProjectFile[]) {
		const ids = new Set(editable.map((file) => file.id));
		const saved = get(editorSettingsStore).restoreTabs ? loadTabs(this.projectId) : null;
		this.tabs = saved?.tabs.filter((id) => ids.has(id)) ?? [];
		const entry = this.files.find((file) => file.path === this.entrypoint) ?? editable[0];
		this.activeId = saved && ids.has(saved.active) ? saved.active : (this.tabs[0] ?? entry?.id ?? '');
	}

	select = (file: ProjectFile) => {
		noteFileOpened(this.projectId, file.id);
		if (file.kind === 'text') this.showText(file.id);
		else this.previewId = file.id;
	};

	showText(fileId: string) {
		this.activeId = fileId;
		this.previewId = '';
	}

	private async add(path: string): Promise<ProjectFile | null> {
		const response = await fetch(`${this.address}/files`, jsonRequest('POST', { path, kind: 'text', content: '' }));
		if (!response.ok) return null;
		const file: ProjectFile = await response.json();
		this.files = [...this.files, file].sort((first, second) => first.path.localeCompare(second.path));
		return file;
	}

	createFile = async (path: string) => {
		const file = await this.add(path);
		if (!file) return;
		this.connect(file);
		this.showText(file.id);
	};

	createFolder = async (path: string) => {
		await this.add(placeholderPath(path));
	};

	upload = (fileList: FileList, folder = '') => {
		const chosen = [...fileList];
		const conflicts = conflictingUploads(chosen.map((file) => file.name), folder, this.files.map((file) => file.path));
		if (conflicts.length > 0) this.pendingUpload = { files: chosen, folder, conflicts };
		else void this.send(chosen, folder);
	};

	resolveUpload = (keepBoth: boolean) => {
		if (!this.pendingUpload) return;
		const { files: chosen, folder, conflicts } = this.pendingUpload;
		this.pendingUpload = null;
		if (!keepBoth) {
			void this.send(chosen, folder);
			return;
		}
		const taken = new Set([...this.files.map((file) => file.path), ...chosen.map((file) => uploadPath(folder, file.name))]);
		const renamed = chosen.map((file) => {
			if (!conflicts.includes(file.name)) return file;
			const name = keepBothName(file.name, folder, taken);
			taken.add(uploadPath(folder, name));
			return new File([file], name, { type: file.type, lastModified: file.lastModified });
		});
		void this.send(renamed, folder);
	};

	private async send(chosen: File[], folder: string) {
		const form = new FormData();
		if (folder) form.append('folder', folder);
		for (const file of chosen) form.append('file', file);
		const response = await fetch(`${this.address}/files/upload`, { method: 'POST', body: form });
		if (!response.ok) {
			alert(`Upload failed: ${(await response.text()) || response.statusText}`);
			return;
		}
		await this.load();
		this.events.filesChanged();
		this.events.uploaded();
	}

	private relocate(fileId: string, path: string) {
		this.files = this.files.map((file) => (file.id === fileId ? { ...file, path } : file));
		renameOpenFile(fileId, path);
	}

	private forget(removed: ProjectFile[]) {
		const removedIds = new Set(removed.map((file) => file.id));
		for (const fileId of removedIds) {
			closeFile(fileId);
			forgetPosition(this.positionKey(fileId));
		}
		this.files = this.files.filter((file) => !removedIds.has(file.id));
		const nextTab = removedIds.has(this.activeId) ? tabAfterClosing(this.tabs, this.activeId) : this.activeId;
		this.tabs = this.tabs.filter((id) => !removedIds.has(id));
		if (!this.files.some((file) => file.id === this.activeId)) {
			this.activeId = removedIds.has(nextTab) ? (this.tabs[0] ?? '') : nextTab;
		}
	}

	private async applyEntrypoint(response: Response) {
		const result: { entrypoint: string } = await response.json();
		this.entrypoint = result.entrypoint;
		this.events.filesChanged();
	}

	renameFile = async (file: ProjectFile, path: string) => {
		const response = await fetch(`${this.address}/files/${file.id}`, jsonRequest('PATCH', { path }));
		if (!response.ok) return;
		this.relocate(file.id, path);
		await this.applyEntrypoint(response);
	};

	renameFolder = async (from: string, to: string) => {
		const response = await fetch(`${this.address}/folders`, jsonRequest('PATCH', { from, to }));
		if (!response.ok) return;
		for (const file of this.inFolder(from)) this.relocate(file.id, `${to}/${file.path.slice(from.length + 1)}`);
		await this.applyEntrypoint(response);
	};

	async deleteFile(file: ProjectFile) {
		const response = await fetch(`${this.address}/files/${file.id}`, { method: 'DELETE' });
		if (!response.ok) return;
		this.forget([file]);
		await this.applyEntrypoint(response);
	}

	async deleteFolder(folder: string) {
		const response = await fetch(`${this.address}/folders?path=${encodeURIComponent(folder)}`, { method: 'DELETE' });
		if (!response.ok) return;
		this.forget(this.inFolder(folder));
		await this.applyEntrypoint(response);
	}

	setEntrypoint = async (file: ProjectFile) => {
		const response = await fetch(`${this.address}/entrypoint`, jsonRequest('PUT', { entrypoint: file.path }));
		if (response.ok) await this.applyEntrypoint(response);
	};

	closeTab = (fileId: string) => {
		if (fileId === this.activeId) this.activeId = tabAfterClosing(this.tabs, fileId);
		this.tabs = this.tabs.filter((id) => id !== fileId);
	};

	reorderTab = (draggedId: string, targetId: string) => {
		const from = this.tabs.indexOf(draggedId);
		const to = this.tabs.indexOf(targetId);
		if (from === -1 || to === -1) return;
		const next = [...this.tabs];
		next.splice(from, 1);
		next.splice(from < to ? to - 1 : to, 0, draggedId);
		this.tabs = next;
	};
}
