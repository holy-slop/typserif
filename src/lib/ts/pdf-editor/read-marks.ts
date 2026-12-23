import type { PDFDict, PDFDocument, PDFObject } from 'pdf-lib';
import type { Mark } from './marks';
import { parseMark } from './parse-mark';

export const MARK_KEY = 'TypserifMark';

export type PdfLibrary = typeof import('pdf-lib');

export interface EditablePdf {
	base: ArrayBuffer;
	marks: Mark[];
	isSigned: boolean;
}

export class ProtectedPdfError extends Error {}

function textOf(library: PdfLibrary, value: PDFObject | undefined) {
	return value instanceof library.PDFHexString || value instanceof library.PDFString ? value.decodeText() : null;
}

function ownMark(library: PdfLibrary, annotation: PDFDict, page: number): Mark | null {
	const { PDFName } = library;
	const stored = textOf(library, annotation.lookup(PDFName.of(MARK_KEY)));
	if (!stored) return null;
	try {
		const { mark, modified } = JSON.parse(stored) as { mark: unknown; modified: unknown };
		const isUnchanged = textOf(library, annotation.lookup(PDFName.of('M'))) === modified;
		const parsed = isUnchanged ? parseMark(mark) : null;
		return parsed && { ...parsed, page };
	} catch {
		return null;
	}
}

function deleteAppearance(library: PdfLibrary, document: PDFDocument, annotation: PDFDict) {
	const { PDFDict, PDFName, PDFRef, PDFStream } = library;
	const appearances = annotation.lookup(PDFName.of('AP'));
	const reference = appearances instanceof PDFDict ? appearances.get(PDFName.of('N')) : undefined;
	if (!(reference instanceof PDFRef)) return;
	const appearance = document.context.lookup(reference);
	const resources = appearance instanceof PDFStream ? appearance.dict.lookup(PDFName.of('Resources')) : undefined;
	const pictures = resources instanceof PDFDict ? resources.lookup(PDFName.of('XObject')) : undefined;
	const picture = pictures instanceof PDFDict ? pictures.get(PDFName.of('Picture')) : undefined;
	if (picture instanceof PDFRef) document.context.delete(picture);
	document.context.delete(reference);
}

function takeMarks(library: PdfLibrary, document: PDFDocument): Mark[] {
	const taken: Mark[] = [];
	document.getPages().forEach((page, pageIndex) => {
		const annotations = page.node.Annots();
		if (!annotations) return;
		for (let index = annotations.size() - 1; index >= 0; index--) {
			const reference = annotations.get(index);
			const annotation = document.context.lookup(reference);
			const mark = annotation instanceof library.PDFDict ? ownMark(library, annotation, pageIndex + 1) : null;
			if (!mark) continue;
			taken.unshift(mark);
			deleteAppearance(library, document, annotation as PDFDict);
			annotations.remove(index);
			if (reference instanceof library.PDFRef) document.context.delete(reference);
		}
	});
	return taken;
}

function hasSignature(library: PdfLibrary, document: PDFDocument) {
	const { PDFDict, PDFName, PDFNumber } = library;
	const form = document.catalog.lookup(PDFName.of('AcroForm'));
	const flags = form instanceof PDFDict ? form.lookup(PDFName.of('SigFlags')) : undefined;
	return flags instanceof PDFNumber && (flags.asNumber() & 1) === 1;
}

export async function readMarks(bytes: ArrayBuffer): Promise<EditablePdf> {
	const library = await import('pdf-lib');
	const document = await library.PDFDocument.load(bytes, { updateMetadata: false }).catch(() => null);
	if (!document) throw new ProtectedPdfError('This PDF is protected or damaged, so it can only be viewed.');
	const isSigned = hasSignature(library, document);
	const marks = takeMarks(library, document);
	const base = marks.length > 0 ? new Uint8Array(await document.save()).buffer : bytes;
	return { base, marks, isSigned };
}
