import type { DriveSelection } from './selection.svelte';
import { boxBetween, edgeScrollSpeed, keysInBox, movedFarEnough, type Box, type ItemBox, type Point } from './selection-box';

const START_DISTANCE = 5;
const SCROLL_EDGE = 48;
const MAX_SCROLL_SPEED = 18;
const ITEM_SELECTOR = '[data-drive-item]';
const IGNORED_START = `${ITEM_SELECTOR}, [data-keep-selection], .action-menu-container, button, a, input, select, textarea, label`;

interface Drag {
    container: HTMLElement;
    start: Point;
    pointer: Point;
    items: ItemBox[];
    keptKeys: string[];
    previousKeys: string[];
    frame: number;
}

export class DragSelect {
    box = $state<Box | null>(null);
    private drag: Drag | null = null;
    private selection: DriveSelection;
    private onStart: () => void;

    constructor(selection: DriveSelection, onStart: () => void) {
        this.selection = selection;
        this.onStart = onStart;
    }

    press(event: PointerEvent, container: HTMLElement) {
        if (this.drag || event.button !== 0 || event.pointerType === 'touch') return;
        if ((event.target as HTMLElement).closest(IGNORED_START)) return;
        const bounds = container.getBoundingClientRect();
        if (event.clientX >= bounds.left + container.clientWidth) return;

        const pointer = { x: event.clientX, y: event.clientY };
        const addsToSelection = event.shiftKey || event.ctrlKey || event.metaKey;
        const previousKeys = [...this.selection.keys];
        this.drag = {
            container,
            start: this.contentPoint(container, pointer),
            pointer,
            items: [],
            keptKeys: addsToSelection ? previousKeys : [],
            previousKeys,
            frame: 0
        };
        window.addEventListener('pointermove', this.move);
        window.addEventListener('pointerup', this.release);
        window.addEventListener('pointercancel', this.stop);
        window.addEventListener('blur', this.stop);
        window.addEventListener('keydown', this.cancelOnEscape, true);
    }

    stop = () => {
        if (!this.drag) return;
        cancelAnimationFrame(this.drag.frame);
        this.drag = null;
        this.box = null;
        window.removeEventListener('pointermove', this.move);
        window.removeEventListener('pointerup', this.release);
        window.removeEventListener('pointercancel', this.stop);
        window.removeEventListener('blur', this.stop);
        window.removeEventListener('keydown', this.cancelOnEscape, true);
    };

    private move = (event: PointerEvent) => {
        const drag = this.drag;
        if (!drag) return;
        if (event.buttons === 0) {
            this.stop();
            return;
        }
        drag.pointer = { x: event.clientX, y: event.clientY };
        if (this.box || !movedFarEnough(drag.start, this.contentPoint(drag.container, drag.pointer), START_DISTANCE)) return;
        window.getSelection()?.removeAllRanges();
        drag.items = this.measureItems(drag.container);
        this.onStart();
        this.update();
    };

    private release = () => {
        if (this.box) this.ignoreNextClick();
        this.stop();
    };

    private cancelOnEscape = (event: KeyboardEvent) => {
        if (event.key !== 'Escape' || !this.drag || !this.box) return;
        event.preventDefault();
        event.stopImmediatePropagation();
        this.selection.replace(this.drag.previousKeys);
        window.addEventListener('pointerup', () => this.ignoreNextClick(), { once: true });
        this.stop();
    };

    private update = () => {
        const drag = this.drag;
        if (!drag) return;
        this.scrollNearEdges(drag);
        this.box = boxBetween(drag.start, this.contentPoint(drag.container, drag.pointer));
        this.selection.replace([...drag.keptKeys, ...keysInBox(drag.items, this.box)]);
        drag.frame = requestAnimationFrame(this.update);
    };

    private scrollNearEdges({ container, pointer }: Drag) {
        const bounds = container.getBoundingClientRect();
        const speed = edgeScrollSpeed(pointer.y, bounds.top, bounds.bottom, SCROLL_EDGE, MAX_SCROLL_SPEED);
        if (speed !== 0) container.scrollTop += speed;
    }

    private contentPoint(container: HTMLElement, pointer: Point): Point {
        const bounds = container.getBoundingClientRect();
        const x = Math.min(Math.max(pointer.x - bounds.left, 0), container.clientWidth);
        const y = Math.min(Math.max(pointer.y - bounds.top, 0), container.clientHeight);
        return { x: x + container.scrollLeft, y: y + container.scrollTop };
    }

    private measureItems(container: HTMLElement): ItemBox[] {
        const bounds = container.getBoundingClientRect();
        const offsetX = container.scrollLeft - bounds.left;
        const offsetY = container.scrollTop - bounds.top;
        return Array.from(container.querySelectorAll<HTMLElement>(ITEM_SELECTOR)).map((element) => {
            const item = element.getBoundingClientRect();
            return {
                key: element.dataset.driveItem ?? '',
                box: { left: item.left + offsetX, top: item.top + offsetY, right: item.right + offsetX, bottom: item.bottom + offsetY }
            };
        });
    }

    private ignoreNextClick() {
        const ignore = (event: MouseEvent) => {
            event.preventDefault();
            event.stopPropagation();
        };
        window.addEventListener('click', ignore, { capture: true, once: true });
        setTimeout(() => window.removeEventListener('click', ignore, true));
    }
}
