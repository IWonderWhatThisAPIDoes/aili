/**
 * @jest-environment jsdom
 */

import { beforeEach, describe, expect, it } from '@jest/globals';
import { DOMOrderMap, ORDER_MAP_CHILD } from '../../src/ordered-dom';

function makeElem(): Element {
    return document.createElement('div');
}

describe(DOMOrderMap, () => {
    let orderMap: DOMOrderMap<number>;
    let container: Element;

    beforeEach(() => {
        container = makeElem();
        orderMap = new DOMOrderMap(container);
    });

    it('inserts elements into container', () => {
        const a = makeElem(),
            b = makeElem();
        orderMap.setOrder(a, 0);
        orderMap.setOrder(b, 0);
        expect(container.children).toContain(a);
        expect(container.children).toContain(b);
    });

    it('assigns marker class to child elements', () => {
        const a = makeElem();
        orderMap.setOrder(a, 0);
        expect(a.classList).toContain(ORDER_MAP_CHILD);
    });

    it('removes child when detached', () => {
        const a = makeElem();
        orderMap.setOrder(a, 0);
        orderMap.remove(a);
        expect(container.children).not.toContain(a);
    });

    it('removes marker class when detached', () => {
        const a = makeElem();
        orderMap.setOrder(a, 0);
        orderMap.remove(a);
        expect(a.classList).not.toContain(ORDER_MAP_CHILD);
    });

    it('inserts elements in order', () => {
        const a = makeElem(),
            b = makeElem(),
            c = makeElem();
        orderMap.setOrder(a, 2);
        orderMap.setOrder(b, 1);
        orderMap.setOrder(c, 3);
        expect(container.children[0]).toBe(b);
        expect(container.children[1]).toBe(a);
        expect(container.children[2]).toBe(c);
    });

    it('updates order of elements', () => {
        const a = makeElem(),
            b = makeElem(),
            c = makeElem();
        orderMap.setOrder(a, 0);
        orderMap.setOrder(b, 0);
        orderMap.setOrder(c, 0);
        orderMap.setOrder(a, 1);
        orderMap.setOrder(b, -1);
        expect(container.children[0]).toBe(b);
        expect(container.children[1]).toBe(c);
        expect(container.children[2]).toBe(a);
    });

    it('updates order of elements that are already in place', () => {
        const a = makeElem(),
            b = makeElem(),
            c = makeElem();
        container.append(a, b, c);
        orderMap.setOrder(a, 0);
        orderMap.setOrder(b, 2);
        orderMap.setOrder(c, 1);
        expect(container.children[0]).toBe(a);
        expect(container.children[1]).toBe(c);
        expect(container.children[2]).toBe(b);
    });

    it('ignores elements that are not tracked', () => {
        const a = makeElem(),
            b = makeElem(),
            c = makeElem();
        container.append(c);
        orderMap.setOrder(a, 1);
        orderMap.setOrder(b, 0);
        const trackedChildren = container.querySelectorAll(`.${ORDER_MAP_CHILD}`);
        expect(trackedChildren[0]).toBe(b);
        expect(trackedChildren[1]).toBe(a);
        expect(trackedChildren).not.toContain(c);
    });
});
