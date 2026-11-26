import { beforeEach, describe, expect, it } from '@jest/globals';
import { Testbed } from './utils';
import * as vis from '../../src';

const TITLE = 'Table Title';
/**
 * Keys and contents of children against which the table should be tested
 */
const CHILD_CONTENT: { readonly [key: string]: string } = {
    key1: 'hello',
    '123': 'world',
    './*+': 'aaaaa',
    '': 'bbbbb',
};

describe(vis.KeyValueTableViewModel, () => {
    let t: Testbed;
    const rootElementTagName = vis.TAG_KVT;
    const theElementSelector = `.${vis.CLASS_KVT}`;
    const theadSelector = `${theElementSelector} thead`;
    const trSelector = `${theElementSelector} tbody > tr`;
    const childSelector = `${theElementSelector} .${vis.CLASS_CELL}`;

    beforeEach(
        async () => (t = await Testbed.createFixture(rootElementTagName, theElementSelector)),
    );

    function insertChildren(): Promise<void> {
        return t.rootElement((root, children) => {
            for (const key in children) {
                const child = new vis.VisElement(vis.TAG_CELL);
                child.attributes.set('key', key);
                child.attributes.set('value', children[key]);
                child.parent = root;
            }
        }, CHILD_CONTENT);
    }

    async function verifyChildren(): Promise<void> {
        // Extract the text content of all rows
        const rows = await t.appContainer.$$(trSelector);
        const rowTexts = await Promise.all(
            rows.map(r => r.getProperty('textContent').then(t => t.jsonValue())),
        );
        // There should be one row for each child
        expect(rows).toHaveLength(Object.keys(CHILD_CONTENT).length);
        // Each row should contain its child's key and value
        for (const key in CHILD_CONTENT) {
            expect(rowTexts).toContain(`${key}${CHILD_CONTENT[key]}`);
        }
    }

    async function verifyNoChildrenInLayout(): Promise<void> {
        const children = await t.appContainer.$$(childSelector);
        const childBounds = await Promise.all(children.map(child => child.boundingBox()));
        // There should be no children or they should have no layout set
        // Either the child will not appear at all or it will not have a layout defined
        childBounds.forEach(bb => expect(bb).toBeNull());
    }

    async function verifyAllChildrenInLayout(): Promise<void> {
        const children = await t.appContainer.$$(childSelector);
        const childBounds = await Promise.all(children.map(child => child.boundingBox()));
        // There should be one row for each child
        expect(childBounds).toHaveLength(Object.keys(CHILD_CONTENT).length);
        // All children should have layout defined
        childBounds.forEach(bb => expect(bb).not.toBeNull());
    }

    it('renders as an element with the correct class', async () => {
        await t.setupViewport();
        expect(await t.appContainer.$$(t.theElementSelector)).toHaveLength(1);
    });

    it('has nonzero size even when empty', async () => {
        await t.setupViewport();
        const bounds = await t.boundingBox();
        expect(bounds.width).toBeGreaterThan(0);
        expect(bounds.height).toBeGreaterThan(0);
    });

    it('does not contain a header by default', async () => {
        await t.setupViewport();
        expect(await t.appContainer.$$(theadSelector)).toHaveLength(0);
    });

    it('contains a header if set beforehand', async () => {
        await t.rootElement((root, title) => root.attributes.set('title', title), TITLE);
        await t.setupViewport();
        expect(await t.textContent(theadSelector)).toBe(TITLE);
    });

    it('contains a header if set afterwards', async () => {
        await t.setupViewport();
        await t.rootElement((root, title) => root.attributes.set('title', title), TITLE);
        expect(await t.textContent(theadSelector)).toBe(TITLE);
    });

    it('does not contain a header after it is removed', async () => {
        await t.rootElement((root, title) => root.attributes.set('title', title), TITLE);
        await t.setupViewport();
        await t.rootElement(root => root.attributes.set('title', undefined));
        expect(await t.appContainer.$$(theadSelector)).toHaveLength(0);
    });

    it('contains pre-existing children as table rows labeled with their keys', async () => {
        await insertChildren();
        await t.setupViewport();
        await verifyChildren();
    });

    it('contains children inserted afterwardds as table rows labeled with their keys', async () => {
        await t.setupViewport();
        await insertChildren();
        await verifyChildren();
    });

    it('has all values aligned to the right', async () => {
        await t.setupViewport();
        await t.rootElement(root => {
            const child1 = new vis.VisElement(vis.TAG_CELL);
            const child2 = new vis.VisElement(vis.TAG_CELL);
            child1.attributes.set('size', '2');
            child2.attributes.set('size', '4');
            child1.parent = root;
            child2.parent = root;
        });
        const children = await t.appContainer.$$(childSelector);
        const childBounds = await Promise.all(children.map(Testbed.boundingBoxOf));
        expect(children).toHaveLength(2);
        // Right edges should align
        expect(childBounds[0].x + childBounds[0].width).toBeCloseTo(
            childBounds[1].x + childBounds[1].width,
        );
    });

    it('does not render children when collapsed', async () => {
        await insertChildren();
        await t.rootElement(root => root.attributes.set('collapse', 'true'));
        await t.setupViewport();
        await verifyNoChildrenInLayout();
    });

    it('renders children when collapsible but expanded', async () => {
        await insertChildren();
        await t.rootElement(root => root.attributes.set('collapse', 'false'));
        await t.setupViewport();
        await verifyAllChildrenInLayout();
    });

    it('hides children when manually collapsed', async () => {
        await insertChildren();
        await t.rootElement(root => root.attributes.set('collapse', 'false'));
        await t.setupViewport();
        const header = await t.appContainer.$('thead td');
        await header?.click();
        await verifyNoChildrenInLayout();
    });

    it('renders children when manually expanded', async () => {
        await insertChildren();
        await t.rootElement(root => root.attributes.set('collapse', 'true'));
        await t.setupViewport();
        const header = await t.appContainer.$('thead td');
        await header?.click();
        await verifyAllChildrenInLayout();
    });

    it('does not hide children when collapse property is not set', async () => {
        await insertChildren();
        await t.setupViewport();
        const header = await t.appContainer.$('thead td');
        // Try to click the header, it should not do anything
        await header?.click();
        await verifyAllChildrenInLayout();
    });
});
