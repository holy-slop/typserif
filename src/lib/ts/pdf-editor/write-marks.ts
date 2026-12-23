import type { PDFDocument, PDFFont, PDFPage } from 'pdf-lib';
import { colorParts, drawMark, HIGHLIGHT_OPACITY, type Drawing } from './mark-drawing';
import { boxAround, corners, markBounds, type Box, type Mark, type Point } from './marks';
import type { PageInfo } from './pdf-document';
import { MARK_KEY, type PdfLibrary } from './read-marks';
import type { Matrix } from './text-runs';

const PRINT_FLAG = 4;

type PlacePoint = (point: Point) => Point;

export function inverted([a, b, c, d, e, f]: Matrix): Matrix {
	const scale = a * d - b * c;
	return [d / scale, -b / scale, -c / scale, a / scale, (c * f - d * e) / scale, (b * e - a * f) / scale];
}

const placedBy = ([a, b, c, d, e, f]: Matrix): PlacePoint => ({ x, y }) => ({ x: a * x + c * y + e, y: b * x + d * y + f });

const flat = (points: Point[]) => points.flatMap(({ x, y }) => [x, y]);

function rectangleOf(box: Box) {
	return [box.x, box.y, box.x + box.width, box.y + box.height];
}

function kindEntries(library: PdfLibrary, mark: Mark, place: PlacePoint) {
	const { PDFHexString, PDFString } = library;
	const color = { C: colorParts(mark.color) };
	switch (mark.kind) {
		case 'highlight':
		case 'underline':
		case 'strikeout': {
			const subtypes = { highlight: 'Highlight', underline: 'Underline', strikeout: 'StrikeOut' };
			const opacity = mark.kind === 'highlight' ? { CA: HIGHLIGHT_OPACITY } : {};
			return { ...color, ...opacity, Subtype: subtypes[mark.kind], QuadPoints: flat(mark.boxes.flatMap(corners).map(place)) };
		}
		case 'pen':
			return { ...color, Subtype: 'Ink', InkList: [flat(mark.points.map(place))], BS: { W: mark.width } };
		case 'rectangle':
			return { ...color, Subtype: 'Square', BS: { W: mark.width } };
		case 'ellipse':
			return { ...color, Subtype: 'Circle', BS: { W: mark.width } };
		case 'line':
		case 'arrow':
			return { ...color, Subtype: 'Line', L: flat([mark.start, mark.end].map(place)), LE: ['None', mark.kind === 'arrow' ? 'OpenArrow' : 'None'], BS: { W: mark.width } };
		case 'text': {
			const appearance = `/Helv ${mark.size} Tf ${colorParts(mark.color).map((part) => part.toFixed(3)).join(' ')} rg`;
			return { Subtype: 'FreeText', DA: PDFString.of(appearance), Contents: PDFHexString.fromText(mark.text) };
		}
		case 'note':
			return { ...color, Subtype: 'Text', Name: 'Comment', Contents: PDFHexString.fromText(mark.text) };
	}
}

function resourcesOf({ font, image }: Drawing) {
	return {
		ExtGState: { Shade: { Type: 'ExtGState', ca: HIGHLIGHT_OPACITY, BM: 'Multiply' } },
		...(font ? { Font: { Text: font.ref } } : {}),
		...(image ? { XObject: { Picture: image.ref } } : {})
	};
}

async function addMark(library: PdfLibrary, document: PDFDocument, page: PDFPage, font: () => PDFFont, mark: Mark, info: PageInfo, author: string) {
	const { PDFHexString, PDFString } = library;
	const matrix = inverted(info.transform);
	const place = placedBy(matrix);
	const bounds = rectangleOf(boxAround(corners(markBounds(mark)).map(place)));
	const drawing = await drawMark(document, font, mark);
	const appearance = document.context.flateStream(`q ${matrix.map((value) => value.toFixed(6)).join(' ')} cm ${drawing.content} Q`, {
		Type: 'XObject',
		Subtype: 'Form',
		BBox: bounds,
		Resources: resourcesOf(drawing)
	});
	const modified = PDFString.fromDate(new Date());
	const annotation = document.context.obj({
		Type: 'Annot',
		...kindEntries(library, mark, place),
		Rect: bounds,
		F: PRINT_FLAG,
		P: page.ref,
		NM: PDFHexString.fromText(mark.id),
		M: modified,
		AP: { N: document.context.register(appearance) },
		...(author ? { T: PDFHexString.fromText(author) } : {}),
		[MARK_KEY]: PDFHexString.fromText(JSON.stringify({ mark, modified: modified.decodeText() }))
	});
	page.node.addAnnot(document.context.register(annotation));
}

export async function writeMarks(base: ArrayBuffer, marks: Mark[], pages: PageInfo[], author: string): Promise<Uint8Array<ArrayBuffer>> {
	if (marks.length === 0) return new Uint8Array(base.slice(0));
	const library = await import('pdf-lib');
	const document = await library.PDFDocument.load(base, { updateMetadata: false });
	const pdfPages = document.getPages();
	let embedded: PDFFont | null = null;
	const font = () => (embedded ??= document.embedStandardFont(library.StandardFonts.Helvetica));
	for (const mark of marks) {
		const page = pdfPages[mark.page - 1];
		const info = pages[mark.page - 1];
		if (page && info) await addMark(library, document, page, font, mark, info, author);
	}
	return new Uint8Array(await document.save());
}
