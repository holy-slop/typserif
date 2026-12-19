/** What a folder share lets an editor do besides editing: add items, and delete them to the owner's trash. */
export type FolderRights = { can_create: boolean; can_delete: boolean };

/** The signed-in user's access to a folder. */
export type FolderAccess = FolderRights & { role: 'owner' | 'editor' | 'suggester' | 'viewer' };

export const noFolderRights: FolderRights = { can_create: false, can_delete: false };

export async function fetchFolderAccess(folderId: string): Promise<FolderAccess | null> {
    const response = await fetch(`/api/folders/${encodeURIComponent(folderId)}/access`);
    return response.ok ? response.json() : null;
}

/**
 * Whether the signed-in user may rename a document or project they reach with `role`: owners may, and so may editors
 * whose share of the item's folder lets them add items there.
 */
export async function mayRename(kind: 'document' | 'project', id: string, role: string | null | undefined): Promise<boolean> {
    if (role === 'owner') return true;
    if (role !== 'editor') return false;
    const response = await fetch(`${kind === 'document' ? '/api/docs' : '/api/projects'}/${encodeURIComponent(id)}`);
    if (!response.ok) return false;
    const item: { folder_id?: string | null } = await response.json();
    if (!item.folder_id) return false;
    return (await fetchFolderAccess(item.folder_id))?.can_create ?? false;
}

/** Keeps `set` up to date with `mayRename`, ignoring answers for an earlier item or role. Use inside an `$effect`. */
export function trackRename(kind: 'document' | 'project', id: string | undefined, role: string | null | undefined, set: (allowed: boolean) => void) {
    set(role === 'owner');
    if (!id || role !== 'editor') return;
    let current = true;
    mayRename(kind, id, role).then((allowed) => current && set(allowed)).catch(() => {});
    return () => {
        current = false;
    };
}
