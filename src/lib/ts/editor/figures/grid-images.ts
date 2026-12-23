import type { ImageCodeFormat, ImageLibrary } from '../image-library';
import type { GridSyntax } from './figure-grid';

export interface GridImage {
	key: string;
	name: string;
	choose: () => Promise<string>;
}

export interface GridImageSource {
	load: () => Promise<GridImage[]>;
	loadPreviews: (images: GridImage[], isCurrent: () => boolean, onloaded: (image: GridImage, preview: string) => void) => Promise<void>;
	build: (reference: string) => string;
}

export function gridImageSource(library: ImageLibrary, format: ImageCodeFormat, syntax: GridSyntax): GridImageSource {
	const thumbnails = new Map<string, string>();

	return {
		async load() {
			const images = (await library.load()).filter((image) => !image.drawingPath);
			return images.map(({ section, key, name, thumbnail, choose }) => {
				const imageKey = `${section}:${key}`;
				thumbnails.set(imageKey, thumbnail);
				return { key: imageKey, name, choose };
			});
		},
		async loadPreviews(images, isCurrent, onloaded) {
			for (const image of images) {
				const thumbnail = thumbnails.get(image.key);
				if (thumbnail && isCurrent()) onloaded(image, thumbnail);
			}
		},
		build: (reference) => format.build(reference, syntax === 'latex' ? '\\linewidth' : '100%')
	};
}
