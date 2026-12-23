import { withWorkspace } from '../account/workspace';
import { PdfConflictError, type PdfStorage } from '../pdf-editor/pdf-storage';
import { isShareFile, storageFor } from '../pdf-editor/share-file';
import type { ProjectFile } from './project-tree';

const PDF_MIME = 'application/pdf';
const SHARE_FILE_MIME = 'application/octet-stream';

export interface FileDetails {
    id: string;
    name: string;
    owner_id: string;
    folder_id: string | null;
    effective_role: 'owner' | 'editor' | 'viewer';
    updated_at: string | null;
}

export const isPdfName = (name: string) => /\.(pdf|tys)$/i.test(name);

export const pdfFilePage = (fileId: string) => `/pdf/${fileId}`;

async function checked(response: Response, fallback: string) {
    if (response.status === 409) throw new PdfConflictError(await response.text());
    if (!response.ok) throw new Error((await response.text()) || fallback);
    return response;
}

function uploadedFile(bytes: Uint8Array<ArrayBuffer>, name: string) {
    return new File([bytes], name, { type: isShareFile(name) ? SHARE_FILE_MIME : PDF_MIME });
}

function formWith(bytes: Uint8Array<ArrayBuffer>, name: string) {
    const form = new FormData();
    form.append('file', uploadedFile(bytes, name));
    return form;
}

export async function loadFileDetails(fileId: string): Promise<FileDetails> {
    return (await checked(await fetch(`/api/files/${fileId}/details`), 'Could not open the file')).json();
}

export function drivePdfStorage(fileId: string, name: string): PdfStorage {
    const url = `/api/files/${fileId}/data`;
    const currentVersion = async () => (await loadFileDetails(fileId)).updated_at ?? '';
    return storageFor(name, {
        currentVersion,
        async load() {
            const version = await currentVersion();
            const response = await checked(await fetch(withWorkspace(url), { cache: 'no-store' }), 'Could not open the PDF');
            return { bytes: await response.arrayBuffer(), version };
        },
        async save(bytes, version) {
            const response = await fetch(`${url}?base=${encodeURIComponent(version)}`, { method: 'PUT', body: formWith(bytes, name) });
            const saved: { updated_at?: string | null } = await (await checked(response, 'Could not save the PDF')).json();
            return saved.updated_at ?? '';
        }
    });
}

export function projectPdfStorage(projectId: string, file: ProjectFile): PdfStorage {
    const filesUrl = `/api/projects/${projectId}/files`;

    async function currentFile() {
        const files: ProjectFile[] = await (await checked(await fetch(filesUrl), 'Could not open the PDF')).json();
        const current = files.find((candidate) => candidate.id === file.id);
        if (!current) throw new Error('This file is no longer in the project.');
        return current;
    }

    const currentVersion = async () => (await currentFile()).updated_at ?? '';
    return storageFor(file.path, {
        currentVersion,
        async load() {
            const version = await currentVersion();
            const response = await checked(await fetch(`${filesUrl}/${file.id}`, { cache: 'no-store' }), 'Could not open the PDF');
            return { bytes: await response.arrayBuffer(), version };
        },
        async save(bytes, version) {
            const current = await currentFile();
            if ((current.updated_at ?? '') !== version) throw new PdfConflictError('This file was changed somewhere else');
            const separator = current.path.lastIndexOf('/');
            const form = new FormData();
            if (separator > 0) form.append('folder', current.path.slice(0, separator));
            form.append('file', uploadedFile(bytes, current.path.slice(separator + 1)));
            await checked(await fetch(`${filesUrl}/upload`, { method: 'POST', body: form }), 'Could not save the PDF');
            return currentVersion();
        }
    });
}
