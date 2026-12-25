export type UploadStatus = 'waiting' | 'uploading' | 'saving' | 'done' | 'failed';

export interface UploadItem {
    id: number;
    name: string;
    sizeBytes: number;
    fraction: number;
    status: UploadStatus;
    error: string;
}

const HIDE_DELAY_MS = 4000;

class UploadQueue {
    items = $state<UploadItem[]>([]);
    finished = $derived(this.items.every((item) => item.status === 'done' || item.status === 'failed'));
    private nextId = 1;
    private hideTimer: ReturnType<typeof setTimeout> | undefined;

    add(files: File[]): UploadItem[] {
        clearTimeout(this.hideTimer);
        if (this.finished) this.items = [];
        const firstNew = this.items.length;
        for (const file of files) {
            this.items.push({ id: this.nextId++, name: file.name, sizeBytes: file.size, fraction: 0, status: 'waiting', error: '' });
        }
        return this.items.slice(firstNew);
    }

    showProgress(item: UploadItem, fraction: number) {
        item.fraction = fraction;
        item.status = fraction >= 1 ? 'saving' : 'uploading';
    }

    complete(item: UploadItem) {
        item.fraction = 1;
        item.status = 'done';
        this.hideWhenAllDone();
    }

    fail(item: UploadItem, error: unknown) {
        item.status = 'failed';
        item.error = (error instanceof Error && error.message) || 'Upload failed.';
    }

    clear() {
        clearTimeout(this.hideTimer);
        this.items = [];
    }

    private hideWhenAllDone() {
        if (this.items.every((item) => item.status === 'done')) this.hideTimer = setTimeout(() => this.clear(), HIDE_DELAY_MS);
    }
}

export const uploadQueue = new UploadQueue();
