import type { Attachment } from 'svelte/attachments';

export interface PinchZoomTarget {
    /** The current zoom, in percent. */
    zoom: () => number;
    /** Sets the zoom, in percent, keeping the content under the given client point in place. */
    zoomAt: (zoom: number, clientX: number, clientY: number) => void;
}

/** Safari's trackpad pinch event, which no standard type describes. */
interface GestureEvent extends UIEvent {
    scale: number;
    clientX: number;
    clientY: number;
}

const WHEEL_ZOOM_SPEED = 0.01;
const MAX_WHEEL_STEP = 25;
const LINE_PIXELS = 16;
const PAGE_PIXELS = 800;
const WHEEL_GESTURE_GAP_MS = 250;

function wheelPixels(event: WheelEvent): number {
    if (event.deltaMode === WheelEvent.DOM_DELTA_LINE) return event.deltaY * LINE_PIXELS;
    if (event.deltaMode === WheelEvent.DOM_DELTA_PAGE) return event.deltaY * PAGE_PIXELS;
    return event.deltaY;
}

/** The factor one Ctrl+wheel event zooms by: trackpad pinches send small deltas, mouse wheels large ones, so each event is capped. */
export function wheelZoomFactor(event: WheelEvent): number {
    const pixels = Math.max(-MAX_WHEEL_STEP, Math.min(MAX_WHEEL_STEP, wheelPixels(event)));
    return Math.exp(-pixels * WHEEL_ZOOM_SPEED);
}

function touchDistance(first: Touch, second: Touch): number {
    return Math.hypot(first.clientX - second.clientX, first.clientY - second.clientY);
}

function touchMiddle(first: Touch, second: Touch) {
    return { x: (first.clientX + second.clientX) / 2, y: (first.clientY + second.clientY) / 2 };
}

/**
 * Zooms an element's content with pinch gestures instead of zooming the whole page:
 * Ctrl+wheel (trackpad pinches in Chromium and Firefox, Ctrl+mouse wheel), Safari's gesture events and two-finger touch.
 * Two fingers also pan the element while they pinch.
 */
export function pinchZoom(target: PinchZoomTarget): Attachment<HTMLElement> {
    return (element) => {
        let wheelZoom = 0;
        let lastWheel = 0;
        let gestureStart = 0;
        let touchStart: { distance: number; zoom: number; middle: { x: number; y: number } } | null = null;

        function wheel(event: WheelEvent) {
            if (!event.ctrlKey) return;
            event.preventDefault();
            if (event.timeStamp - lastWheel > WHEEL_GESTURE_GAP_MS) wheelZoom = target.zoom();
            lastWheel = event.timeStamp;
            wheelZoom *= wheelZoomFactor(event);
            target.zoomAt(wheelZoom, event.clientX, event.clientY);
        }

        function gestureStartHandler(event: Event) {
            event.preventDefault();
            gestureStart = target.zoom();
        }

        function gestureChange(event: Event) {
            event.preventDefault();
            if (touchStart) return;
            const gesture = event as GestureEvent;
            target.zoomAt(gestureStart * gesture.scale, gesture.clientX, gesture.clientY);
        }

        function preventGesture(event: Event) {
            event.preventDefault();
        }

        function touchStartHandler(event: TouchEvent) {
            if (event.touches.length !== 2) {
                touchStart = null;
                return;
            }
            const [first, second] = [event.touches[0], event.touches[1]];
            touchStart = { distance: touchDistance(first, second), zoom: target.zoom(), middle: touchMiddle(first, second) };
        }

        function touchMove(event: TouchEvent) {
            if (!touchStart || event.touches.length !== 2) return;
            event.preventDefault();
            const [first, second] = [event.touches[0], event.touches[1]];
            const middle = touchMiddle(first, second);
            element.scrollBy(touchStart.middle.x - middle.x, touchStart.middle.y - middle.y);
            touchStart.middle = middle;
            if (touchStart.distance > 0) target.zoomAt(touchStart.zoom * (touchDistance(first, second) / touchStart.distance), middle.x, middle.y);
        }

        function touchEnd(event: TouchEvent) {
            if (event.touches.length < 2) touchStart = null;
        }

        element.addEventListener('wheel', wheel, { passive: false });
        element.addEventListener('gesturestart', gestureStartHandler);
        element.addEventListener('gesturechange', gestureChange);
        element.addEventListener('gestureend', preventGesture);
        element.addEventListener('touchstart', touchStartHandler, { passive: true });
        element.addEventListener('touchmove', touchMove, { passive: false });
        element.addEventListener('touchend', touchEnd);
        element.addEventListener('touchcancel', touchEnd);
        return () => {
            element.removeEventListener('wheel', wheel);
            element.removeEventListener('gesturestart', gestureStartHandler);
            element.removeEventListener('gesturechange', gestureChange);
            element.removeEventListener('gestureend', preventGesture);
            element.removeEventListener('touchstart', touchStartHandler);
            element.removeEventListener('touchmove', touchMove);
            element.removeEventListener('touchend', touchEnd);
            element.removeEventListener('touchcancel', touchEnd);
        };
    };
}
