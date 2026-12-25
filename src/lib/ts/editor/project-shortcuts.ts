import { registerShortcut } from './keybinds/shortcut-manager';
import { openFilePalette, openTextSearch } from './palette';

/** Runs the project's search shortcuts on the keys the user bound them to. Returns the function that stops them. */
export function listenForProjectShortcuts(canReplace: () => boolean) {
	const unregisters = [
		registerShortcut('searchEverywhere', (event) => {
			if (!event.repeat) openFilePalette();
			return true;
		}),
		registerShortcut('findInFiles', () => {
			openTextSearch(false);
			return true;
		}),
		registerShortcut('replaceInFiles', () => {
			openTextSearch(canReplace());
			return true;
		})
	];
	return () => {
		for (const unregister of unregisters) unregister();
	};
}
