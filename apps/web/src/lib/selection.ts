/** Whether an in-flight detail response still belongs to the selected record. */
export function selectionIsCurrent(
  at: number,
  id: string,
  generation: number,
  selected: string | null,
): boolean {
  return at === generation && selected === id;
}

/** Whether a create response may replace the selection it started from. */
export function createIsCurrent(
  at: number,
  generation: number,
  selected: string | null,
  previous: string | null,
): boolean {
  return at === generation && selected === previous;
}
