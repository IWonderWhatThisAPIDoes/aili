/**
 * Attribute containers with change detection.
 *
 * @module
 */

import { Hook, Hookable, ObserverHandle } from 'aili-hooligan';

/**
 * Read-only view over {@link AttributeMap} that does not permit
 * modifications. Registering observers is still allowed.
 */
export interface ReadonlyAttributeMap {
    /**
     * Object that contains the values of all present attributes.
     */
    readonly attrs: { readonly [key: string]: string };
    /**
     * Retrieves a hook that triggers when the value of a specific attribute changes.
     *
     * @param attr Name of the attribute to watch.
     * @return Hook for observing the requested attribute.
     *         Observers receive the new and old value of the attribute.
     *
     * @event
     */
    onChanged(attr: string): Hookable<[string | undefined, string | undefined]>;
    /**
     * Fires when the value of any attribute changes.
     *
     * Observers receive the name of the attribute and its new and old value.
     *
     * @event
     */
    readonly onAnyChanged: Hookable<[string, string | undefined, string | undefined]>;
}

/**
 * Container that holds the attributes of a visualization primitive.
 */
export class AttributeMap implements ReadonlyAttributeMap {
    /**
     * Construct an empty attribute map.
     */
    constructor() {
        this._attrs = {};
        this._onChanged = {};
        this._onAnyChanged = new Hook();
    }
    /**
     * Updates the value of an attribute.
     *
     * @param attr Name of the attribute to update.
     * @param value New value of the attribute.
     * @returns Old value of the attribute.
     */
    set(attr: string, value: string | undefined): string | undefined {
        const oldValue = this._attrs[attr];
        // Do nothing if the new value equals old
        if (value === oldValue) {
            return oldValue;
        }
        // Update the attribute value in the map
        if (value === undefined) {
            delete this._attrs[attr];
        } else {
            this._attrs[attr] = value;
        }
        // Trigger update hooks
        this._onChanged[attr]?.trigger(value, oldValue);
        this._onAnyChanged.trigger(attr, value, oldValue);
        // Return the original value in case the caller needs it
        return oldValue;
    }
    get attrs(): { readonly [key: string]: string } {
        return this._attrs;
    }
    onChanged(attr: string): Hookable<[string | undefined, string | undefined]> {
        return (this._onChanged[attr] ??= new Hook());
    }
    get onAnyChanged(): Hookable<[string, string | undefined, string | undefined]> {
        return this._onAnyChanged;
    }
    private readonly _attrs: { [key: string]: string };
    private readonly _onChanged: { [key: string]: Hook<[string | undefined, string | undefined]> };
    private readonly _onAnyChanged: Hook<[string, string | undefined, string | undefined]>;
}

/**
 * Shorthand for binding {@link ReadonlyAttributeMap.onChanged}
 * observers to multiple attributes in a single container.
 *
 * For all attributes that have a value set, the observers are called immediately.
 *
 * @param attributes The attribute container to observe.
 * @param bindings Observers assigned to individual attributes by their names.
 * @returns Handle to the registered observers that can be used to unhook them.
 *
 * @example
 * ```
 * setAttributeBindings(attributeMap, {
 *     foo() {
 *         console.log('foo changed');
 *     }
 *     bar(newValue) {
 *         console.log('bar changed to ' + newValue);
 *     }
 * });
 * ```
 */
export function setAttributeBindings(
    attributes: ReadonlyAttributeMap,
    bindings: Record<string, (newValue: string | undefined, oldValue: string | undefined) => void>,
): ObserverHandle {
    const observers: ObserverHandle[] = [];
    for (const key in bindings) {
        const currentValue = attributes.attrs[key];
        const observer = attributes.onChanged(key).hook(bindings[key]);
        if (currentValue !== undefined) bindings[key](currentValue, undefined);
        observers.push(observer);
    }
    return {
        unhook(): void {
            observers.forEach(observer => observer.unhook());
        },
    };
}
