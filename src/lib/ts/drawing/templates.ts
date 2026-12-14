export interface ShapeSkeleton {
    type: 'rectangle' | 'ellipse' | 'diamond' | 'arrow' | 'text' | 'line';
    x: number;
    y: number;
    width?: number;
    height?: number;
    text?: string;
    label?: { text: string };
    points?: [number, number][];
    strokeStyle?: 'solid' | 'dashed';
}

export interface BuiltInTemplate {
    id: string;
    name: string;
    description: string;
    icon: string;
    shapes: ShapeSkeleton[];
}

function box(x: number, y: number, text: string, type: ShapeSkeleton['type'] = 'rectangle', width = 180, height = 70): ShapeSkeleton {
    return { type, x, y, width, height, label: { text } };
}

function connector(type: 'arrow' | 'line', x: number, y: number, steps: [number, number][], label?: string): ShapeSkeleton {
    const points: [number, number][] = [[0, 0], ...steps];
    const xs = points.map(([pointX]) => pointX);
    const ys = points.map(([, pointY]) => pointY);
    return {
        type,
        x,
        y,
        width: Math.max(...xs) - Math.min(...xs),
        height: Math.max(...ys) - Math.min(...ys),
        points,
        ...(label ? { label: { text: label } } : {})
    };
}

const flowchart: ShapeSkeleton[] = [
    box(0, 0, 'Start', 'ellipse'),
    box(0, 140, 'Do something'),
    box(-10, 280, 'Done?', 'diamond', 200, 100),
    box(0, 460, 'End', 'ellipse'),
    box(300, 295, 'Try again'),
    connector('arrow', 90, 70, [[0, 70]]),
    connector('arrow', 90, 210, [[0, 70]]),
    connector('arrow', 90, 380, [[0, 80]], 'Yes'),
    connector('arrow', 190, 330, [[110, 0]], 'No'),
    connector('arrow', 390, 295, [[0, -120], [-210, -120]])
];

const mindMap: ShapeSkeleton[] = [
    box(300, 200, 'Main idea', 'ellipse'),
    box(0, 0, 'Idea 1'),
    box(600, 0, 'Idea 2'),
    box(0, 400, 'Idea 3'),
    box(600, 400, 'Idea 4'),
    connector('line', 320, 210, [[-140, -140]]),
    connector('line', 460, 210, [[140, -140]]),
    connector('line', 320, 260, [[-140, 140]]),
    connector('line', 460, 260, [[140, 140]])
];

const timeline: ShapeSkeleton[] = [
    { type: 'line', x: 0, y: 100, points: [[0, 0], [900, 0]] },
    ...[0, 1, 2, 3].flatMap((index): ShapeSkeleton[] => [
        { type: 'ellipse', x: 100 + index * 230, y: 90, width: 20, height: 20 },
        { type: 'text', x: 60 + index * 230, y: 40, text: `Step ${index + 1}` },
        { type: 'text', x: 60 + index * 230, y: 130, text: 'Date' }
    ])
];

export const builtInTemplates: BuiltInTemplate[] = [
    { id: 'blank', name: 'Blank', description: 'An empty canvas', icon: 'mdi:file-outline', shapes: [] },
    { id: 'flowchart', name: 'Flowchart', description: 'Steps, a decision and arrows', icon: 'mdi:sitemap-outline', shapes: flowchart },
    { id: 'mind-map', name: 'Mind map', description: 'A main idea with branches', icon: 'mdi:head-lightbulb-outline', shapes: mindMap },
    { id: 'timeline', name: 'Timeline', description: 'Four steps on a line', icon: 'mdi:timeline-outline', shapes: timeline }
];

export type TemplateChoice = { kind: 'built-in'; id: string } | { kind: 'drawing'; id: string };

export function templateParameter(choice: TemplateChoice) {
    return `${choice.kind}:${choice.id}`;
}

export function parseTemplateParameter(value: string | null): TemplateChoice | null {
    if (!value) return null;
    const [kind, id] = value.split(':');
    if (kind === 'built-in' && builtInTemplates.some((template) => template.id === id && template.shapes.length > 0)) return { kind, id };
    if (kind === 'drawing' && id) return { kind, id };
    return null;
}

export async function fetchDrawingTemplates(): Promise<{ id: string; title: string }[]> {
    try {
        const res = await fetch('/api/drawings/templates');
        return res.ok ? await res.json() : [];
    } catch {
        return [];
    }
}
