import { AttributeMap, setAttributeBindings } from '../../src/attributes';
import { expect, describe, it, beforeEach, jest } from '@jest/globals';

const ATTRIBUTE_VALUE = '42';
const OTHER_ATTRIBUTE_VALUE = 'hello';

describe(AttributeMap, () => {
    let map: AttributeMap;
    const mockObserver = jest.fn().mockName('changeObserver');

    beforeEach(() => {
        mockObserver.mockClear();
        map = new AttributeMap();
    });

    it('initializes entries as empty', () => {
        expect(map.attrs.someAttribute).toBeUndefined();
    });

    it('keeps entries that have been created', () => {
        map.set('someAttribute', ATTRIBUTE_VALUE);
        expect(map.attrs.someAttribute).toBe(ATTRIBUTE_VALUE);
    });

    it('clears entries that are reset', () => {
        map.set('someAttribute', ATTRIBUTE_VALUE);
        map.set('someAttribute', undefined);
        expect(map.attrs.someAttribute).toBeUndefined();
    });

    it('triggers the observer when value changes', () => {
        map.onChanged('someAttribute').hook(mockObserver);
        map.set('someAttribute', ATTRIBUTE_VALUE);
        map.set('someAttribute', OTHER_ATTRIBUTE_VALUE);
        map.set('someAttribute', undefined);
        expect(mockObserver).toHaveBeenCalledWith(ATTRIBUTE_VALUE, undefined);
        expect(mockObserver).toHaveBeenCalledWith(OTHER_ATTRIBUTE_VALUE, ATTRIBUTE_VALUE);
        expect(mockObserver).toHaveBeenCalledWith(undefined, OTHER_ATTRIBUTE_VALUE);
    });

    it('does not trigger the observer when re-emptied', () => {
        map.onChanged('someAttribute').hook(mockObserver);
        map.set('someAttribute', undefined);
        expect(mockObserver).not.toHaveBeenCalled();
    });

    it('does not trigger the observer when same value is re-assigned', () => {
        map.set('someAttribute', ATTRIBUTE_VALUE);
        map.onChanged('someAttribute').hook(mockObserver);
        map.set('someAttribute', ATTRIBUTE_VALUE);
        expect(mockObserver).not.toHaveBeenCalled();
    });

    it('triggers global observer when any value changes', () => {
        map.onAnyChanged.hook(mockObserver);
        map.set('someAttribute', ATTRIBUTE_VALUE);
        map.set('otherAttribute', OTHER_ATTRIBUTE_VALUE);
        map.set('someAttribute', undefined);
        expect(mockObserver).toHaveBeenCalledWith('someAttribute', ATTRIBUTE_VALUE, undefined);
        expect(mockObserver).toHaveBeenCalledWith(
            'otherAttribute',
            OTHER_ATTRIBUTE_VALUE,
            undefined,
        );
        expect(mockObserver).toHaveBeenCalledWith('someAttribute', undefined, ATTRIBUTE_VALUE);
    });
});

describe(setAttributeBindings, () => {
    const mockFooChangedObserver = jest.fn().mockName('fooChangedObserver');
    let map: AttributeMap;

    beforeEach(() => {
        mockFooChangedObserver.mockClear();
        map = new AttributeMap();
    });

    it('triggers observers when value is changed later', () => {
        setAttributeBindings(map, { foo: mockFooChangedObserver });
        map.set('foo', ATTRIBUTE_VALUE);
        map.set('foo', OTHER_ATTRIBUTE_VALUE);
        map.set('foo', undefined);
        expect(mockFooChangedObserver).toHaveBeenCalledWith(ATTRIBUTE_VALUE, undefined);
        expect(mockFooChangedObserver).toHaveBeenCalledWith(OTHER_ATTRIBUTE_VALUE, ATTRIBUTE_VALUE);
        expect(mockFooChangedObserver).toHaveBeenCalledWith(undefined, OTHER_ATTRIBUTE_VALUE);
    });

    it('triggers observers when value is already present', () => {
        map.set('foo', ATTRIBUTE_VALUE);
        setAttributeBindings(map, { foo: mockFooChangedObserver });
        expect(mockFooChangedObserver).toHaveBeenCalledWith(ATTRIBUTE_VALUE, undefined);
    });

    it('does not trigger observers when no value is present', () => {
        setAttributeBindings(map, { foo: mockFooChangedObserver });
        expect(mockFooChangedObserver).not.toHaveBeenCalled();
    });

    it('does not trigger observers after unhooking', () => {
        const observer = setAttributeBindings(map, { foo: mockFooChangedObserver });
        observer.unhook();
        map.set('foo', ATTRIBUTE_VALUE);
        expect(mockFooChangedObserver).not.toHaveBeenCalled();
    });
});
