import { workspaceHeaders } from '../account/workspace';
import type { DocumentLanguage } from '../editor/document-language';
import { uploadQueue } from './upload-queue.svelte';
import { sendUpload } from './upload-request';

const DRAWING_EXTENSION = /\.excalidraw$/i;

async function createDocument(title: string, folderId: string | null, content: string, language: DocumentLanguage) {
    return fetch('/api/docs', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ title, folder_id: folderId || undefined, content, language })
    });
}

type UploadTarget = { folderId: string | null; latexEnabled: boolean; headers: Record<string, string> };

async function documentUpload(file: File, { folderId, latexEnabled }: UploadTarget): Promise<string | null> {
    const drawingMatch = file.name.match(DRAWING_EXTENSION);
    const sourceMatch = file.name.match(latexEnabled ? /\.(typ|tex)$/i : /\.(typ)$/i);
    const match = drawingMatch ?? sourceMatch;
    if (!match) return null;
    const sourceLanguage = sourceMatch?.[1].toLowerCase() === 'tex' ? 'latex' : 'typst';
    return JSON.stringify({
        title: file.name.slice(0, -match[0].length),
        folder_id: folderId || undefined,
        content: await file.text(),
        language: drawingMatch ? 'drawing' : sourceLanguage
    });
}

async function uploadOne(file: File, target: UploadTarget, onProgress: (fraction: number) => void): Promise<string[]> {
    const documentBody = await documentUpload(file, target);
    if (documentBody !== null) {
        await sendUpload({ url: '/api/docs', body: documentBody, headers: { ...target.headers, 'Content-Type': 'application/json' }, onProgress });
        return [];
    }
    const form = new FormData();
    form.append('file', file);
    const folderQuery = target.folderId ? `?folder_id=${encodeURIComponent(target.folderId)}` : '';
    const response = await sendUpload({ url: `/api/files${folderQuery}`, body: form, headers: target.headers, onProgress });
    const uploaded: { font_families?: string[] } = JSON.parse(response);
    return uploaded.font_families ?? [];
}

export async function uploadToDrive(files: File[], folderId: string | null, latexEnabled: boolean): Promise<string[]> {
    const target: UploadTarget = { folderId, latexEnabled, headers: workspaceHeaders() };
    const items = uploadQueue.add(files);
    const fontFamilies = new Set<string>();
    for (const [index, file] of files.entries()) {
        const item = items[index];
        uploadQueue.showProgress(item, 0);
        try {
            const families = await uploadOne(file, target, (fraction) => uploadQueue.showProgress(item, fraction));
            families.forEach((family) => fontFamilies.add(family));
            uploadQueue.complete(item);
        } catch (error) {
            uploadQueue.fail(item, error);
        }
    }
    return [...fontFamilies];
}

export async function importWithPandoc(file: File, folderId: string | null): Promise<string> {
    const form = new FormData();
    form.append('file', file);
    const converted = await fetch('/api/import/pandoc', { method: 'POST', body: form });
    if (!converted.ok) throw new Error(`Failed to import document: ${await converted.text()}`);
    const created = await createDocument(file.name.replace(/\.[^/.]+$/, ''), folderId, await converted.text(), 'typst');
    if (!created.ok) throw new Error('Failed to create imported document.');
    return (await created.json()).id;
}
