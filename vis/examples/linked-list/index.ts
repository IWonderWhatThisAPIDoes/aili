/**
 * Renders a short linked list. Each node is represented
 * as a key-value table.
 *
 * @module
 */

import {
    DEFAULT_MODEL_FACTORY,
    GraphLayoutDirection,
    GraphLayoutModel,
    TAG_CELL,
    TAG_GRAPH,
    TAG_KVT,
    TAG_TEXT,
    Viewport,
    VisConnector,
    VisElement,
} from '../../src';

addEventListener('load', () => {
    // Constants
    const LENGTH = 4;
    const NODE_SPACING = 100; // pixels
    const POINTER_NODE_SIZE = 0.5; // em
    const POINTER_NODE_COLOR = '#857';

    // Create visualization elements
    const root = new VisElement(TAG_GRAPH);
    const nodes = Array.from({ length: LENGTH }, () => new VisElement(TAG_KVT));
    const valueNodes = Array.from({ length: LENGTH }, () => new VisElement(TAG_TEXT));
    const ptrNodes = Array.from({ length: LENGTH }, () => new VisElement(TAG_CELL));
    const head = new VisElement(TAG_KVT);
    const headPtr = new VisElement(TAG_CELL);
    const connectors = Array.from({ length: LENGTH }, () => new VisConnector());

    // Shorthand for manipulating all pointer nodes
    const allPtrNodes = [headPtr, ...ptrNodes];

    // Construct visualization tree structure
    nodes.forEach(n => (n.parent = root));
    valueNodes.forEach((n, i) => (n.parent = nodes[i]));
    ptrNodes.forEach((n, i) => (n.parent = nodes[i]));
    head.parent = root;
    headPtr.parent = head;
    connectors.forEach((c, i) => {
        c.start.target = allPtrNodes[i];
        c.end.target = nodes[i];
    });

    // Make it look pretty
    root.attributes.set('layout', GraphLayoutModel.LAYERED);
    root.attributes.set('direction', GraphLayoutDirection.EAST);
    root.attributes.set('gap', String(NODE_SPACING));
    head.attributes.set('title', 'Head');
    nodes.forEach(n => n.attributes.set('title', 'Node'));
    valueNodes.forEach(n => {
        n.attributes.set('key', 'value');
        n.attributes.set('value', String(Math.floor(Math.random() * 100)));
    });
    allPtrNodes.forEach(n => {
        n.attributes.set('key', 'next');
        n.attributes.set('size', String(POINTER_NODE_SIZE));
        n.attributes.set('shape', 'circle');
        n.attributes.set('fill', POINTER_NODE_COLOR);
    });
    allPtrNodes.at(-1)?.attributes.set('shape', 'square');
    connectors.forEach(c => {
        c.end.attributes.set('decoration', 'arrow');
        c.end.attributes.set('anchor', 'northwest');
    });

    // Attach to the DOM
    const container = document.getElementById('app');
    if (!container) {
        throw Error('Viewport container not found');
    }
    new Viewport(container, DEFAULT_MODEL_FACTORY).root = root;
});
