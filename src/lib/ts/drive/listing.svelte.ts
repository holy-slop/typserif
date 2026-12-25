import type { DriveCategory } from './filters';

async function readList(response: Response, previous: any[]): Promise<any[]> {
    return response.ok ? response.json() : previous;
}

export class DriveListing {
    folders = $state<any[]>([]);
    projects = $state<any[]>([]);
    documents = $state<any[]>([]);
    files = $state<any[]>([]);
    loading = $state(true);
    private listedPlace: string | null = null;
    private latestLoad = 0;

    get empty() {
        return this.folders.length === 0 && this.projects.length === 0 && this.documents.length === 0 && this.files.length === 0;
    }

    private start(place: string) {
        if (place !== this.listedPlace) {
            this.folders = [];
            this.projects = [];
            this.documents = [];
            this.files = [];
            this.listedPlace = null;
            this.loading = true;
        }
        this.latestLoad += 1;
        return this.latestLoad;
    }

    async load(teamId: string | null, folderId: string | null) {
        const place = `${teamId ?? ''}/${folderId ?? ''}`;
        const load = this.start(place);
        try {
            const parentQuery = folderId ? `?parent_id=${folderId}` : '';
            const folderQuery = folderId ? `?folder_id=${folderId}` : '';
            const [folders, projects, documents, files] = await Promise.all([
                fetch(`/api/folders${parentQuery}`),
                fetch(`/api/projects${folderQuery}`),
                fetch(`/api/docs${folderQuery}`),
                fetch(`/api/files${folderQuery}`)
            ]);
            const lists = await Promise.all([
                readList(folders, this.folders),
                readList(projects, this.projects),
                readList(documents, this.documents),
                readList(files, this.files)
            ]);
            if (load !== this.latestLoad) return;
            [this.folders, this.projects, this.documents, this.files] = lists;
            this.listedPlace = place;
        } finally {
            if (load === this.latestLoad) this.loading = false;
        }
    }

    remove(category: DriveCategory, id: string) {
        const others = (items: any[]) => items.filter((item) => item.id !== id);
        if (category === 'folder') this.folders = others(this.folders);
        else if (category === 'project') this.projects = others(this.projects);
        else if (category === 'document') this.documents = others(this.documents);
        else this.files = others(this.files);
    }

    setFolderColor(folderId: string, color: string | null) {
        this.folders = this.folders.map((folder) => (folder.id === folderId ? { ...folder, color } : folder));
    }

    replaceFile = (updated: any) => {
        this.files = this.files.map((file) => (file.id === updated.id ? { ...file, ...updated } : file));
    };
}

export class SharedListing {
    folders = $state<any[]>([]);
    projects = $state<any[]>([]);
    documents = $state<any[]>([]);
    loading = $state(false);

    get empty() {
        return this.folders.length === 0 && this.projects.length === 0 && this.documents.length === 0;
    }

    async load() {
        this.loading = true;
        try {
            const [folders, documents, projects] = await Promise.all([
                fetch('/api/folders/shared'),
                fetch('/api/docs/shared'),
                fetch('/api/projects/shared')
            ]);
            this.folders = await readList(folders, this.folders);
            this.documents = await readList(documents, this.documents);
            this.projects = await readList(projects, this.projects);
        } catch {}
        this.loading = false;
    }
}
