/**
 * Renders a data structure as a key-value table.
 * Demonstrates compound key-value entries of various types.
 *
 * @module
 */

import {
    DEFAULT_MODEL_FACTORY,
    TAG_CELL,
    TAG_CHECKBOX,
    TAG_KVT,
    TAG_ROW,
    TAG_TEXT,
    Viewport,
    VisElement,
} from '../../src';

const ALPHABET = 'abcdefghijklmnopqrstuvwxyz';
const HEX_DIGITS = '0123456789abcdef';

function randomWord(characters: string, length: number) {
    return Array.from(
        { length },
        () => characters[Math.floor(Math.random() * characters.length)],
    ).join('');
}

addEventListener('load', () => {
    // The root table
    const root = new VisElement(TAG_KVT);
    root.attributes.set('title', 'Entity Data');

    // Position entry, rendered as a second, smaller table
    const position = new VisElement(TAG_KVT);
    const posNodes = Array.from({ length: 3 }, () => new VisElement(TAG_TEXT));
    position.parent = root;
    posNodes.forEach(n => (n.parent = position));
    position.attributes.set('key', 'position');
    posNodes[0].attributes.set('key', 'x');
    posNodes[1].attributes.set('key', 'y');
    posNodes[2].attributes.set('key', 'z');
    posNodes.forEach(n => n.attributes.set('value', String(Math.floor(Math.random() * 100))));

    // Visibility entry, rendered as a checkbox
    const isvisible = new VisElement(TAG_CHECKBOX);
    isvisible.parent = root;
    isvisible.attributes.set('key', 'visible');
    isvisible.attributes.set('checked', 'true');

    // Tags entry, rendered as a row of cell elements
    const tags = new VisElement(TAG_ROW);
    const tagNodes = Array.from({ length: 3 }, () => new VisElement(TAG_CELL));
    tags.parent = root;
    tagNodes.forEach(n => (n.parent = tags));
    tags.attributes.set('key', 'markers');
    tags.attributes.set('gap', '0.5');
    tagNodes.forEach(n => {
        n.attributes.set('value', String(Math.floor(Math.random() * 100)));
        n.attributes.set('fill', '#' + randomWord(HEX_DIGITS, 6));
    });

    // Attributes entry, rendered as another sub-table
    const attributes = new VisElement(TAG_KVT);
    const attrNodes = Array.from({ length: 5 }, () => new VisElement(TAG_TEXT));
    attributes.parent = root;
    attrNodes.forEach(n => (n.parent = attributes));
    attributes.attributes.set('key', 'attributes');
    attributes.attributes.set('title', 'Map');
    attrNodes.forEach(n => {
        n.attributes.set('key', randomWord(ALPHABET, 5));
        n.attributes.set('value', randomWord(ALPHABET, 5));
    });

    // Attach to the DOM
    const container = document.getElementById('app');
    if (!container) {
        throw Error('Viewport container not found');
    }
    new Viewport(container, DEFAULT_MODEL_FACTORY).root = root;
});
