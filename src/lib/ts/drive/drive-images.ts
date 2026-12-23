import { DRIVE_SECTION, freePath, type ImageLibrary } from '../editor/image-library';
import { resolveRelativePath } from '../editor/markdown-preview';
import { fileDataUrl } from './item-info';

const SAME_FOLDER_SECTION = 'In this folder';

export interface DriveImage {
    id: string;
    path: string;
    size_bytes: number;
    updated_at: string | null;
}

export interface DriveImages {
    file_path: string;
    images: DriveImage[];
}

export const folderOf = (path: string) => path.split('/').slice(0, -1).join('/');

export const pathIn = (folder: string, name: string) => (folder ? `${folder}/${name}` : name);

export function driveImageUrl(images: DriveImage[], filePath: string, href: string): string | null {
    const path = resolveRelativePath(filePath, href);
    const image = images.find((candidate) => candidate.path === path);
    return image ? fileDataUrl(image) : null;
}

export async function loadDriveImages(fileId: string): Promise<DriveImages> {
    const response = await fetch(`/api/files/${fileId}/images`);
    if (!response.ok) throw new Error((await response.text()) || 'Failed to load images.');
    return response.json();
}

async function uploadBeside(folderId: string | null, file: File, name: string): Promise<string> {
    const form = new FormData();
    form.append('file', file, name);
    const response = await fetch(`/api/files${folderId ? `?folder_id=${encodeURIComponent(folderId)}` : ''}`, { method: 'POST', body: form });
    if (!response.ok) throw new Error((await response.text()) || 'Upload failed.');
    const uploaded: { files: string[] } = await response.json();
    return uploaded.files[0] ?? name;
}

export function driveImageLibrary(fileId: string, folderId: string | null, onLoaded: (loaded: DriveImages) => void): ImageLibrary {
    async function refresh() {
        const loaded = await loadDriveImages(fileId);
        onLoaded(loaded);
        return loaded;
    }

    return {
        async load() {
            const { file_path, images } = await refresh();
            const folder = folderOf(file_path);
            const isBeside = (image: DriveImage) => folderOf(image.path) === folder;
            return [...images.filter(isBeside), ...images.filter((image) => !isBeside(image))].map((image) => ({
                key: image.id,
                name: image.path,
                section: isBeside(image) ? SAME_FOLDER_SECTION : DRIVE_SECTION,
                sizeBytes: image.size_bytes,
                thumbnail: fileDataUrl(image),
                choose: async () => image.path
            }));
        },
        async upload(file) {
            const { file_path, images } = await refresh();
            const taken = new Set(images.map((image) => image.path));
            const path = freePath(pathIn(folderOf(file_path), file.name), taken);
            const name = await uploadBeside(folderId, file, path.split('/').pop() ?? file.name);
            await refresh();
            return pathIn(folderOf(file_path), name);
        }
    };
}
