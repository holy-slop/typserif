/** Where an uploaded file lands in a project: inside `folder`, or at the top level when it is empty. */
export function uploadPath(folder: string, name: string) {
	return folder ? `${folder}/${name}` : name;
}

function isZip(name: string) {
	return name.toLowerCase().endsWith('.zip');
}

/** The names among `names` that would replace a project file, since the server stores uploads over files at the same path. ZIP archives are unpacked, so they are skipped. */
export function conflictingUploads(names: string[], folder: string, existingPaths: Iterable<string>) {
	const existing = new Set(existingPaths);
	return names.filter((name) => !isZip(name) && existing.has(uploadPath(folder, name)));
}

/** A free name for a copy of `name` in `folder`, numbered before the extension: `fig.png` becomes `fig (1).png`. */
export function keepBothName(name: string, folder: string, taken: Set<string>) {
	const dot = name.lastIndexOf('.');
	const [stem, extension] = dot > 0 ? [name.slice(0, dot), name.slice(dot)] : [name, ''];
	for (let number = 1; ; number++) {
		const candidate = `${stem} (${number})${extension}`;
		if (!taken.has(uploadPath(folder, candidate))) return candidate;
	}
}
