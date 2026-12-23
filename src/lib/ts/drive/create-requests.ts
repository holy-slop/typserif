import type { DocumentLanguage } from '#lib/ts/editor/document-language';

export type CreateDialog =
    | { kind: 'document' | 'project'; language: DocumentLanguage }
    | { kind: 'folder' | 'drawing' | 'markdown' | 'import-document' | 'import-zip' | 'import-git' };

async function create(address: string, body: Record<string, string | undefined>): Promise<{ id: string }> {
    const response = await fetch(address, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(body)
    });
    if (!response.ok) throw new Error((await response.text()) || 'This could not be created.');
    return response.json();
}

export async function createFolder(name: string, parentId: string | null) {
    await create('/api/folders', { name, parent_id: parentId ?? undefined });
}

export async function createDocument(title: string, folderId: string | null, language: DocumentLanguage | 'drawing') {
    return (await create('/api/docs', { title, folder_id: folderId ?? undefined, language })).id;
}

export async function createProject(name: string, folderId: string | null, language: DocumentLanguage) {
    return (await create('/api/projects', { name, folder_id: folderId ?? undefined, language })).id;
}
