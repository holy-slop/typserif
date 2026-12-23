import { fileType } from './filters';
import { pdfFilePage } from './pdf-files';
import { isEditableTextName, textFilePage } from './text-files';

export interface DriveFile {
    id: string;
    name: string;
    mime_type?: string | null;
}

export const fileViewPage = (fileId: string) => `/view/${fileId}`;

export function isMediaFile(file: DriveFile) {
    return /^(image|audio|video)[/]/i.test(file.mime_type ?? '');
}

export function filePage(file: DriveFile): string | null {
    const type = fileType(file);
    if (type === 'font' || isMediaFile(file)) return null;
    if (type === 'pdf') return pdfFilePage(file.id);
    return isEditableTextName(file.name) ? textFilePage(file.id) : fileViewPage(file.id);
}
