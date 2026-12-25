import * as Y from 'yjs';
import { FileConflictError, loadTextFile, saveTextFile, type TextFile } from './text-files';

const AUTOSAVE_DELAY_MS = 1500;

export type SaveState = 'saved' | 'unsaved' | 'saving' | 'failed' | 'conflict';

const withUnixLineEnds = (content: string) => content.replace(/\r\n?/g, '\n');

export class TextFileSession {
    readonly doc = new Y.Doc();
    readonly text = this.doc.getText('content');
    readonly undoManager: Y.UndoManager;
    readonly editorProvider = { awareness: null };

    saveState = $state<SaveState>('saved');
    problem = $state('');

    private savedHash: string;
    private revision = 0;
    private savedRevision = 0;
    private autosaveTimer: ReturnType<typeof setTimeout> | undefined;
    private running: Promise<void> | null = null;

    constructor(private readonly fileId: string, file: TextFile) {
        this.savedHash = file.hash;
        this.text.insert(0, withUnixLineEnds(file.content));
        this.undoManager = new Y.UndoManager(this.text);
        this.text.observe(this.handleChange);
    }

    get hasUnsavedChanges() {
        return this.saveState !== 'saved';
    }

    async save(): Promise<void> {
        clearTimeout(this.autosaveTimer);
        while (this.running) await this.running;
        if (this.revision === this.savedRevision || this.saveState === 'conflict') return;
        this.running = this.write();
        await this.running;
    }

    async keepOwnVersion() {
        try {
            this.savedHash = (await loadTextFile(this.fileId)).hash;
        } catch (error) {
            this.problem = (error as Error).message;
            return;
        }
        this.saveState = 'unsaved';
        await this.save();
    }

    async loadOtherVersion() {
        let latest: TextFile;
        try {
            latest = await loadTextFile(this.fileId);
        } catch (error) {
            this.problem = (error as Error).message;
            return;
        }
        this.doc.transact(() => {
            this.text.delete(0, this.text.length);
            this.text.insert(0, withUnixLineEnds(latest.content));
        });
        clearTimeout(this.autosaveTimer);
        this.savedHash = latest.hash;
        this.savedRevision = this.revision;
        this.problem = '';
        this.saveState = 'saved';
    }

    close() {
        void this.save();
        this.text.unobserve(this.handleChange);
        this.undoManager.destroy();
    }

    private handleChange = () => {
        this.revision += 1;
        if (this.saveState === 'conflict') return;
        if (this.saveState !== 'saving') this.saveState = 'unsaved';
        clearTimeout(this.autosaveTimer);
        this.autosaveTimer = setTimeout(() => this.save(), AUTOSAVE_DELAY_MS);
    };

    private async write() {
        const revision = this.revision;
        this.saveState = 'saving';
        this.problem = '';
        try {
            this.savedHash = await saveTextFile(this.fileId, this.text.toString(), this.savedHash);
            this.savedRevision = revision;
            this.saveState = this.revision === revision ? 'saved' : 'unsaved';
        } catch (error) {
            this.saveState = error instanceof FileConflictError ? 'conflict' : 'failed';
            this.problem = (error as Error).message;
        } finally {
            this.running = null;
        }
    }
}
