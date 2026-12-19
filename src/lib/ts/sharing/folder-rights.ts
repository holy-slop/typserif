/** What a folder share lets an editor do besides editing: add items, and delete them to the owner's trash. */
export type FolderRights = { can_create: boolean; can_delete: boolean };

/** The signed-in user's access to a folder. */
export type FolderAccess = FolderRights & { role: 'owner' | 'editor' | 'suggester' | 'viewer' };

export const noFolderRights: FolderRights = { can_create: false, can_delete: false };

export async function fetchFolderAccess(folderId: string): Promise<FolderAccess | null> {
    const response = await fetch(`/api/folders/${encodeURIComponent(folderId)}/access`);
    return response.ok ? response.json() : null;
}
