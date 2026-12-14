/** How long after the last keystroke the user counts as no longer typing. */
export const TYPING_QUIET_MS = 300;

let lastEdit = -Infinity;

/** Called for local edits (not remote collaborator changes) so preview work can wait for a pause. */
export function noteTyping() {
	lastEdit = performance.now();
}

export function msSinceTyping() {
	return performance.now() - lastEdit;
}

export function isTyping() {
	return msSinceTyping() < TYPING_QUIET_MS;
}
