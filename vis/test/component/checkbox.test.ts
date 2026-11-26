import { beforeEach, describe, expect, it } from '@jest/globals';
import * as vis from '../../src';
import { Testbed } from './utils';

describe(vis.CheckboxViewModel, () => {
    let t: Testbed;
    const rootElementTagName = vis.TAG_CHECKBOX;
    const theElementSelector = `.${vis.CLASS_CHECKBOX}`;

    beforeEach(
        async () => (t = await Testbed.createFixture(rootElementTagName, theElementSelector)),
    );

    it('renders as an element with the correct class', async () => {
        await t.setupViewport();
        expect(await t.appContainer.$$(t.theElementSelector)).toHaveLength(1);
    });

    it('is unchecked by default', async () => {
        await t.setupViewport();
        expect(await t.appContainer.$$(`${t.theElementSelector}:not(:checked)`)).toHaveLength(1);
    });

    it('is checked if set beforehand', async () => {
        await t.rootElement(root => root.attributes.set('checked', 'true'));
        await t.setupViewport();
        expect(await t.appContainer.$$(`${t.theElementSelector}:checked`)).toHaveLength(1);
    });

    it('is checked if set afterwards', async () => {
        await t.setupViewport();
        await t.rootElement(root => root.attributes.set('checked', 'true'));
        expect(await t.appContainer.$$(`${t.theElementSelector}:checked`)).toHaveLength(1);
    });

    it('does not react to input', async () => {
        await t.setupViewport();
        await (await t.theElement()).click();
        expect(await t.appContainer.$$(`${t.theElementSelector}:not(:checked)`)).toHaveLength(1);
    });
});
