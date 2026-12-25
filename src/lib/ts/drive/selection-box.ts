export interface Point {
    x: number;
    y: number;
}

export interface Box {
    left: number;
    top: number;
    right: number;
    bottom: number;
}

export interface ItemBox {
    key: string;
    box: Box;
}

export function boxBetween(start: Point, end: Point): Box {
    return {
        left: Math.min(start.x, end.x),
        top: Math.min(start.y, end.y),
        right: Math.max(start.x, end.x),
        bottom: Math.max(start.y, end.y)
    };
}

export function overlaps(first: Box, second: Box) {
    return first.left < second.right && first.right > second.left && first.top < second.bottom && first.bottom > second.top;
}

export function keysInBox(items: ItemBox[], selected: Box) {
    return items.filter((item) => overlaps(item.box, selected)).map((item) => item.key);
}

export function movedFarEnough(start: Point, end: Point, distance: number) {
    return Math.hypot(end.x - start.x, end.y - start.y) >= distance;
}

export function edgeScrollSpeed(position: number, start: number, end: number, edgeSize: number, maxSpeed: number) {
    const beforeStart = start + edgeSize - position;
    const pastEnd = position - (end - edgeSize);
    if (beforeStart > 0) return -Math.min(1, beforeStart / edgeSize) * maxSpeed;
    if (pastEnd > 0) return Math.min(1, pastEnd / edgeSize) * maxSpeed;
    return 0;
}
