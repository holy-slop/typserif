import type { EditorView } from '@codemirror/view';
import { parseOutline, type OutlineEntry } from './outline';
import { canMoveSection, moveSection, siblingDestination } from './outline-move';

export interface OutlineDragSource {
	view: () => EditorView | null;
	filePath: () => string;
	entries: () => OutlineEntry[];
}

const OUTLINE_DRAG_TYPE = 'application/x-typserif-section';

function sameEntries(first: OutlineEntry[], second: OutlineEntry[]): boolean {
	return first.length === second.length && first.every((entry, index) => entry.offset === second[index].offset && entry.title === second[index].title);
}

export class OutlineDrag {
	dragged = $state<number | null>(null);
	destination = $state<number | null>(null);

	constructor(private source: OutlineDragSource) {}

	start(event: DragEvent, entry: OutlineEntry) {
		if (!event.dataTransfer) return;
		event.dataTransfer.effectAllowed = 'move';
		event.dataTransfer.setData(OUTLINE_DRAG_TYPE, entry.title);
		this.dragged = entry.offset;
	}

	over(event: DragEvent, entry: OutlineEntry, next: OutlineEntry | undefined) {
		const text = this.text();
		if (this.dragged === null || text === null) return;
		const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
		const isUpperHalf = event.clientY < box.top + box.height / 2;
		const destination = isUpperHalf ? entry.offset : (next?.offset ?? text.length);
		const allowed = canMoveSection(text, this.source.entries(), this.indexOf(this.dragged), destination);
		this.destination = allowed ? destination : null;
		if (allowed) event.preventDefault();
	}

	drop(event: DragEvent) {
		event.preventDefault();
		if (this.dragged !== null && this.destination !== null) this.move(this.indexOf(this.dragged), this.destination);
		this.end();
	}

	end() {
		this.dragged = null;
		this.destination = null;
	}

	isLineAbove(entry: OutlineEntry) {
		return this.destination === entry.offset;
	}

	isLineBelow(next: OutlineEntry | undefined) {
		return !next && this.destination !== null && this.destination === this.text()?.length;
	}

	moveBeside(entry: OutlineEntry, direction: 'up' | 'down') {
		const text = this.text();
		if (text === null) return;
		const index = this.indexOf(entry.offset);
		const destination = siblingDestination(text, this.source.entries(), index, direction);
		if (destination !== null) this.move(index, destination);
	}

	private text() {
		return this.source.view()?.state.doc.toString() ?? null;
	}

	private indexOf(offset: number) {
		return this.source.entries().findIndex((entry) => entry.offset === offset);
	}

	private move(index: number, destination: number) {
		const view = this.source.view();
		if (!view || view.state.readOnly) return;
		const text = view.state.doc.toString();
		const entries = this.source.entries();
		if (!sameEntries(entries, parseOutline(text, this.source.filePath()))) return;
		const move = moveSection(text, entries, index, destination);
		if (!move) return;
		view.dispatch({ changes: move.changes, selection: { anchor: move.headingOffset }, scrollIntoView: true, userEvent: 'move.section' });
	}
}
