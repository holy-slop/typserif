export type DriveView = 'drive' | 'shared' | 'starred' | 'recent';

export interface DriveLocation {
    view: DriveView;
    folderId: string | null;
    ownerId: string | null;
}

export interface FolderPath {
    owner_id: string;
    effective_role: string;
    folders: { id: string; name: string }[];
}

const NAMED_VIEWS: DriveView[] = ['shared', 'starred', 'recent'];

export function readDriveLocation(url: URL): DriveLocation {
    const view = NAMED_VIEWS.find((name) => name === url.searchParams.get('view')) ?? 'drive';
    return { view, folderId: url.searchParams.get('folder'), ownerId: url.searchParams.get('owner') };
}

export function driveLocationUrl({ view, folderId, ownerId }: DriveLocation): string {
    const params = new URLSearchParams();
    if (view !== 'drive') params.set('view', view);
    if (folderId) params.set('folder', folderId);
    if (ownerId) params.set('owner', ownerId);
    const query = params.toString();
    return query ? `/drive?${query}` : '/drive';
}

export function driveUrl(item: { folder_id?: string | null; owner_id?: string | null } | null): string {
    return driveLocationUrl({ view: 'drive', folderId: item?.folder_id ?? null, ownerId: item?.owner_id ?? null });
}

export async function fetchFolderPath(folderId: string): Promise<FolderPath | null> {
    try {
        const response = await fetch(`/api/folders/${encodeURIComponent(folderId)}/path`);
        return response.ok ? await response.json() : null;
    } catch {
        return null;
    }
}
