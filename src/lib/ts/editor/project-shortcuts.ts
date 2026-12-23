import { openFilePalette, openTextSearch } from './palette';

function onlyCommandKey(event: KeyboardEvent) {
	const isMac = /Mac|iPhone|iPad/.test(navigator.platform);
	return isMac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;
}

function shortcutFor(event: KeyboardEvent, canReplace: () => boolean): (() => void) | null {
	if (!onlyCommandKey(event)) return null;
	const key = event.key.toLowerCase();
	if (key === 'p' && !event.shiftKey && !event.altKey) return event.repeat ? () => {} : openFilePalette;
	if (key === 'f' && event.shiftKey) return () => openTextSearch(false);
	if (key === 'h' && event.shiftKey) return () => openTextSearch(canReplace());
	return null;
}

export function listenForProjectShortcuts(canReplace: () => boolean) {
	function handleKeydown(event: KeyboardEvent) {
		const run = shortcutFor(event, canReplace);
		if (!run) return;
		event.preventDefault();
		event.stopPropagation();
		run();
	}
	window.addEventListener('keydown', handleKeydown, { capture: true });
	return () => window.removeEventListener('keydown', handleKeydown, { capture: true });
}
