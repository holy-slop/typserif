import { MarkHistory } from './mark-history.svelte';
import { newMarkId, type Mark, type Point, type TextMarkupKind, type WrittenMark } from './marks';
import type { SelectedText } from './text-selection';
import { openPdfBytes, pageInfos, type PageInfo, type PdfDocument } from './pdf-document';
import { PdfConflictError, type PdfStorage } from './pdf-storage';
import { ProtectedPdfError, readMarks } from './read-marks';
import { textSize } from './text-metrics';
import { loadTextRuns, type TextRun } from './text-runs';
import { palette, type MarkStyle, type Tool } from './tools';
import { writeMarks } from './write-marks';

const AUTOSAVE_DELAY_MS = 2000;

export type PdfSaveState = 'saved' | 'unsaved' | 'saving' | 'failed' | 'conflict';

export interface PdfSessionOptions {
	storage: PdfStorage;
	author: string;
	canEdit: boolean;
	onSaved?: () => void;
}

const messageOf = (error: unknown) => (error instanceof Error ? error.message : String(error));

export class PdfSession {
	document = $state.raw<PdfDocument | null>(null);
	pages = $state.raw<PageInfo[]>([]);
	loading = $state(true);
	loadProblem = $state('');
	viewOnlyReason = $state('');
	isSigned = $state(false);
	saveState = $state<PdfSaveState>('saved');
	saveProblem = $state('');
	tool = $state<Tool>('select');
	style = $state<MarkStyle>({ color: palette[0], width: 2, size: 12 });
	selectedId = $state<string | null>(null);
	editing = $state.raw<WrittenMark | null>(null);
	readonly history = new MarkHistory();

	private base: ArrayBuffer | null = null;
	private version = '';
	private revision = 0;
	private savedRevision = 0;
	private autosaveTimer: ReturnType<typeof setTimeout> | undefined;
	private running: Promise<void> | null = null;
	private closed = false;
	private textRuns = new Map<number, Promise<TextRun[]>>();

	constructor(private readonly options: PdfSessionOptions) {}

	get canEdit() {
		return this.options.canEdit && !this.viewOnlyReason && !this.isSigned;
	}

	get selected() {
		return this.history.marks.find((mark) => mark.id === this.selectedId) ?? null;
	}

	get hasUnsavedChanges() {
		return this.saveState !== 'saved';
	}

	async open() {
		this.loading = true;
		this.loadProblem = '';
		try {
			const { bytes, version } = await this.options.storage.load();
			const { base, marks, isSigned } = await this.separateMarks(bytes);
			const document = await openPdfBytes(base);
			const pages = await pageInfos(document);
			if (this.closed) {
				void document.destroy();
				return;
			}
			void this.document?.destroy();
			this.textRuns.clear();
			this.base = base;
			this.version = version;
			this.document = document;
			this.pages = pages;
			this.isSigned = isSigned;
			this.selectedId = null;
			this.editing = null;
			this.history.reset(marks);
			this.savedRevision = this.revision;
			this.saveState = 'saved';
			this.saveProblem = '';
		} catch (error) {
			this.loadProblem = messageOf(error);
		} finally {
			this.loading = false;
		}
	}

	async close() {
		this.finishWriting();
		this.closed = true;
		await this.save();
		await this.document?.destroy();
	}

	discardChanges() {
		this.savedRevision = this.revision;
		this.saveState = 'saved';
	}

	allowSignedEditing() {
		this.isSigned = false;
	}

	runsOn(page: number): Promise<TextRun[]> {
		let runs = this.textRuns.get(page);
		if (!runs) {
			runs = this.document ? this.document.getPage(page).then(loadTextRuns).catch(() => []) : Promise.resolve([]);
			this.textRuns.set(page, runs);
		}
		return runs;
	}

	useTool(tool: Tool) {
		this.finishWriting();
		this.selectedId = null;
		this.tool = tool;
	}

	add(mark: Mark) {
		this.change([...this.history.marks, mark]);
	}

	markText(kind: TextMarkupKind, selected: SelectedText[]) {
		const added = selected.map(({ page, boxes }) => ({ id: newMarkId(), page, color: this.style.color, kind, boxes }));
		this.selectedId = null;
		this.change([...this.history.marks, ...added]);
	}

	replace(mark: Mark) {
		this.change(this.history.marks.map((existing) => (existing.id === mark.id ? mark : existing)));
	}

	remove(ids: string[]) {
		if (!this.history.marks.some((mark) => ids.includes(mark.id))) return;
		this.change(this.history.marks.filter((mark) => !ids.includes(mark.id)));
		if (this.selectedId && ids.includes(this.selectedId)) this.selectedId = null;
	}

	restyle(style: Partial<MarkStyle>) {
		this.style = { ...this.style, ...style };
		if (this.editing) this.editing = this.restyled(this.editing, style) as WrittenMark;
		else if (this.selected) this.replace(this.restyled(this.selected, style));
	}

	startWriting(kind: WrittenMark['kind'], page: number, position: Point) {
		const base = { id: newMarkId(), page, color: this.style.color, text: '' };
		const size = this.style.size;
		this.selectedId = null;
		this.editing = kind === 'note' ? { ...base, kind, position } : { ...base, kind, size, box: { ...position, ...textSize('', size) } };
	}

	continueWriting(mark: WrittenMark) {
		this.selectedId = null;
		this.editing = mark;
	}

	writeText(text: string) {
		if (this.editing) this.editing = { ...this.editing, text };
	}

	finishWriting() {
		const written = this.editing;
		this.editing = null;
		if (!written) return;
		const existing = this.history.marks.find((mark) => mark.id === written.id);
		if (!written.text.trim()) {
			this.remove([written.id]);
			return;
		}
		const mark = written.kind === 'text' ? { ...written, box: { ...written.box, ...textSize(written.text, written.size) } } : written;
		if (!existing) this.add(mark);
		else if (JSON.stringify(existing) !== JSON.stringify(mark)) this.replace(mark);
		this.selectedId = mark.id;
	}

	undo() {
		this.finishWriting();
		if (this.history.undo()) this.noteChange();
	}

	redo() {
		if (this.history.redo()) this.noteChange();
	}

	async save(): Promise<void> {
		clearTimeout(this.autosaveTimer);
		this.finishWriting();
		clearTimeout(this.autosaveTimer);
		while (this.running) await this.running;
		if (this.revision === this.savedRevision || this.saveState === 'conflict') return;
		this.running = this.write();
		await this.running;
	}

	async overwrite() {
		try {
			this.version = await this.options.storage.currentVersion();
		} catch (error) {
			this.saveProblem = messageOf(error);
			return;
		}
		this.saveState = 'unsaved';
		await this.save();
	}

	async editedPdf(): Promise<Uint8Array<ArrayBuffer>> {
		this.finishWriting();
		if (!this.base) throw new Error('The PDF is not open yet.');
		if (this.history.marks.length === 0) return new Uint8Array(this.base.slice(0));
		return writeMarks(this.base, this.history.marks, this.pages, this.options.author);
	}

	private async separateMarks(bytes: ArrayBuffer) {
		const untouched = { base: bytes, marks: [], isSigned: false };
		try {
			return await readMarks(bytes);
		} catch (error) {
			if (!this.options.canEdit) return untouched;
			if (!(error instanceof ProtectedPdfError)) throw error;
			this.viewOnlyReason = error.message;
			return untouched;
		}
	}

	private restyled(mark: Mark, style: Partial<MarkStyle>): Mark {
		const colored = { ...mark, color: style.color ?? mark.color };
		if ('width' in colored) return { ...colored, width: style.width ?? colored.width };
		if (colored.kind !== 'text') return colored;
		const size = style.size ?? colored.size;
		return { ...colored, size, box: { ...colored.box, ...textSize(colored.text, size) } };
	}

	private change(marks: Mark[]) {
		this.history.change(marks);
		this.noteChange();
	}

	private noteChange() {
		this.revision += 1;
		if (this.saveState === 'conflict') return;
		if (this.saveState !== 'saving') this.saveState = 'unsaved';
		this.planAutosave();
	}

	private planAutosave() {
		clearTimeout(this.autosaveTimer);
		if (this.closed) return;
		this.autosaveTimer = setTimeout(() => {
			if (this.editing) this.planAutosave();
			else void this.save();
		}, AUTOSAVE_DELAY_MS);
	}

	private async write() {
		const revision = this.revision;
		this.saveState = 'saving';
		this.saveProblem = '';
		try {
			this.version = await this.options.storage.save(await this.editedPdf(), this.version);
			this.savedRevision = revision;
			this.saveState = this.revision === revision ? 'saved' : 'unsaved';
			this.options.onSaved?.();
		} catch (error) {
			this.saveState = error instanceof PdfConflictError ? 'conflict' : 'failed';
			this.saveProblem = messageOf(error);
		} finally {
			this.running = null;
		}
	}
}
