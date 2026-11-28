// Whether a page's own read of a tour was overtaken. The host sends a `tour` event whenever the tour changes, and answers `tour` from what it holds; an answer to a question asked
// before an event came is older than the event, and is not drawn over it.

/**
 * `asked`: how many `tour` events the page had had when it asked. `lastEvent`: the number of the last `tour` event of this tour (`undefined`: none yet). An answer is overtaken when an
 * event came after the question.
 */
export function overtaken(asked: number, lastEvent: number | undefined): boolean {
  return lastEvent !== undefined && lastEvent > asked;
}
