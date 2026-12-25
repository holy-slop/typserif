import type { Mark } from './marks';

const MAX_STEPS = 200;

export class MarkHistory {
	marks = $state.raw<Mark[]>([]);
	private past = $state.raw<Mark[][]>([]);
	private future = $state.raw<Mark[][]>([]);

	get canUndo() {
		return this.past.length > 0;
	}

	get canRedo() {
		return this.future.length > 0;
	}

	reset(marks: Mark[]) {
		this.marks = marks;
		this.past = [];
		this.future = [];
	}

	change(marks: Mark[]) {
		this.past = [...this.past, this.marks].slice(-MAX_STEPS);
		this.future = [];
		this.marks = marks;
	}

	undo() {
		const previous = this.past.at(-1);
		if (!previous) return false;
		this.future = [...this.future, this.marks];
		this.past = this.past.slice(0, -1);
		this.marks = previous;
		return true;
	}

	redo() {
		const next = this.future.at(-1);
		if (!next) return false;
		this.past = [...this.past, this.marks];
		this.future = this.future.slice(0, -1);
		this.marks = next;
		return true;
	}
}
