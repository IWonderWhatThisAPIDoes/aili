/**
 * Dynamic ordering of DOM element children.
 *
 * @module
 */

/**
 * CSS class that marks elements that are tracked by a {@link DOMOrderMap}.
 * Do not assign this class manually.
 */
export const ORDER_MAP_CHILD: string = 'aili-ordered-child';

/**
 * Container that handles updating of order of
 * the children of a DOM element.
 */
export class DOMOrderMap<K extends number | string> {
    /**
     * Constructor.
     *
     * @param container DOM element whose children should be ordered.
     */
    constructor(container: Element) {
        this.container = container;
        this.orderMap = new Map();
    }
    /**
     * Inserts a child into the container or updates the order
     * of an existing child.
     *
     * @param child Child element to add or whose order has been updated.
     * @param order New order index of the child.
     */
    setOrder(child: Element, order: K): void {
        const rightSibling = this.getFirstChildAfter(order);
        if (rightSibling !== child) {
            this.container.insertBefore(child, rightSibling);
        }
        this.orderMap.set(child, order);
        child.classList.add(ORDER_MAP_CHILD);
    }
    /**
     * Removes a tracked child from the container.
     *
     * @param child The child element to remove.
     */
    remove(child: Element): void {
        this.orderMap.delete(child);
        child.classList.remove(ORDER_MAP_CHILD);
        child.remove();
    }
    /**
     * Finds the leftmost child whose current order is greater than a specified bound.
     *
     * @param order Order to search for.
     * @returns First child ordered after `order`, or null if such child does not exist.
     */
    private getFirstChildAfter(order: K): Element | null {
        const children = this.container.querySelectorAll(`:scope > .${ORDER_MAP_CHILD}`);
        // It's just binary search, because this language just can't have that built in
        let first = 0,
            firstAfter = children.length;
        while (first != firstAfter) {
            // Find the order of the middle element
            const midpoint = Math.floor((first + firstAfter) / 2);
            const midElement = children[midpoint];
            const midOrder = this.orderMap.get(midElement);

            // Bail if the element has the order class despite not being
            // in the container
            if (midOrder === undefined) {
                console.warn(
                    `DOMOrderMap: Element has the ${ORDER_MAP_CHILD} class, ` +
                        'but is not tracked by the map',
                    midElement,
                );
                return null;
            }

            // Move the search bounds and try again
            if (midOrder <= order) {
                first = midpoint + 1;
            } else {
                firstAfter = midpoint;
            }
        }
        if (firstAfter == children.length) {
            return null;
        } else {
            return children[firstAfter];
        }
    }
    private readonly container: Element;
    private readonly orderMap: Map<Element, K>;
}
