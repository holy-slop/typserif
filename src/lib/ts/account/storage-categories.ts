export interface StorageStats {
    documents_size_bytes: number;
    files_size_bytes: number;
    projects_size_bytes: number;
    fonts_size_bytes?: number;
    trash_size_bytes?: number;
    total_size_bytes: number;
    quota_bytes: number;
}

export interface StorageCategory {
    label: string;
    shortLabel: string;
    colorClass: string;
    bytes: (stats: StorageStats) => number;
}

export const storageCategories: StorageCategory[] = [
    { label: 'Documents', shortLabel: 'Documents', colorClass: 'bg-[var(--color-accent)]', bytes: (stats) => stats.documents_size_bytes },
    { label: 'Images and other files', shortLabel: 'Files', colorClass: 'bg-purple-500', bytes: (stats) => stats.files_size_bytes },
    { label: 'Projects', shortLabel: 'Projects', colorClass: 'bg-teal-500', bytes: (stats) => stats.projects_size_bytes },
    { label: 'Fonts', shortLabel: 'Fonts', colorClass: 'bg-amber-500', bytes: (stats) => stats.fonts_size_bytes ?? 0 },
    { label: 'Trash', shortLabel: 'Trash', colorClass: 'bg-slate-400', bytes: (stats) => stats.trash_size_bytes ?? 0 }
];
