import { writable } from 'svelte/store';

export type InsertDialog = 'image' | 'table' | 'table-editor' | 'data-table' | 'new-drawing' | 'document' | 'symbol' | 'emoji' | 'figure-grid' | 'notation';

export const insertDialogStore = writable<InsertDialog | null>(null);

export const insertOptions: { dialog: InsertDialog; label: string; icon: string }[] = [
    { dialog: 'image', label: 'Image', icon: 'mdi:image-outline' },
    { dialog: 'figure-grid', label: 'Figure grid', icon: 'mdi:view-grid-outline' },
    { dialog: 'notation', label: 'Notation table', icon: 'mdi:sigma' },
    { dialog: 'table', label: 'Table', icon: 'mdi:table' },
    { dialog: 'table-editor', label: 'Edit table', icon: 'mdi:table-edit' },
    { dialog: 'data-table', label: 'Table from file', icon: 'mdi:table-arrow-down' },
    { dialog: 'new-drawing', label: 'New drawing', icon: 'mdi:draw' },
    { dialog: 'document', label: 'Document', icon: 'mdi:file-document-outline' },
    { dialog: 'symbol', label: 'Symbol', icon: 'mdi:omega' },
    { dialog: 'emoji', label: 'Emoji', icon: 'mdi:emoticon-happy-outline' }
];
