import { cpSync, existsSync, rmSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join, sep } from 'node:path';
import type { Plugin } from 'vite';

const FONT_FOLDERS = ['dist/prod/fonts', 'dist/fonts', 'dist/excalidraw-assets'];

function excalidrawFonts(): string | null {
	try {
		const entry = createRequire(import.meta.url).resolve('@excalidraw/excalidraw');
		const packageFolder = entry.slice(0, entry.lastIndexOf(`${sep}dist${sep}`));
		return FONT_FOLDERS.map((folder) => join(packageFolder, folder)).find((folder) => existsSync(folder)) ?? null;
	} catch {
		return null;
	}
}

export function excalidrawAssets(staticFolder: string): Plugin {
	return {
		name: 'excalidraw-assets',
		buildStart() {
			const source = excalidrawFonts();
			if (!source) {
				this.warn('Excalidraw fonts were not found. Run bun install so drawings show their fonts.');
				return;
			}
			const target = join(staticFolder, 'excalidraw', 'fonts');
			rmSync(target, { recursive: true, force: true });
			cpSync(source, target, { recursive: true });
		}
	};
}
