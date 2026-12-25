export function placeSubmenu(node: HTMLElement) {
    const margin = 8;
    const bounds = node.getBoundingClientRect();
    if (bounds.right > window.innerWidth - margin) {
        node.style.left = 'auto';
        node.style.right = '100%';
    }
    const overflow = bounds.bottom - (window.innerHeight - margin);
    if (overflow > 0) node.style.top = `${node.offsetTop - overflow}px`;
}
