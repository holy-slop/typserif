const UNTITLED = 'Untitled';

export class FileConflictError extends Error {}

export interface TextFile {
    name: string;
    owner_id: string;
    folder_id: string | null;
    effective_role: 'owner' | 'editor' | 'viewer';
    content: string;
    hash: string;
}

export const textFilePage = (fileId: string) => `/file/${fileId}`;

export function isEditableTextName(name: string) {
    return /\.(md|markdown|txt|bib|csl|json|ya?ml|toml|typ|tex)$/i.test(name);
}

export async function loadTextFile(fileId: string): Promise<TextFile> {
    const response = await fetch(`/api/files/${fileId}/text`);
    if (!response.ok) throw new Error((await response.text()) || 'Could not open the file');
    return response.json();
}

export async function saveTextFile(fileId: string, content: string, baseHash: string): Promise<string> {
    const response = await fetch(`/api/files/${fileId}/text`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ content, base_hash: baseHash })
    });
    if (response.status === 409) throw new FileConflictError(await response.text());
    if (!response.ok) throw new Error((await response.text()) || 'Could not save the file');
    return (await response.json()).hash;
}

export async function renameTextFile(fileId: string, name: string) {
    const response = await fetch(`/api/files/${fileId}`, {
        method: 'PATCH',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ name })
    });
    if (!response.ok) throw new Error((await response.text()) || 'Could not rename the file');
}

export async function createMarkdownFile(title: string, folderId: string | null): Promise<string> {
    const name = title.trim().replace(/\.(md|markdown)$/i, '') || UNTITLED;
    const form = new FormData();
    form.append('file', new File([`# ${name}\n\n`], `${name}.md`, { type: 'text/markdown' }));
    const response = await fetch(`/api/files${folderId ? `?folder_id=${encodeURIComponent(folderId)}` : ''}`, { method: 'POST', body: form });
    if (!response.ok) throw new Error((await response.text()) || 'Could not create the file');
    return (await response.json()).ids[0];
}
