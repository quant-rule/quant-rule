/**
 * Roving focus for horizontal tablists.
 *
 * The shared tab strip and the one hand-rendered tablist use the same key
 * mapping, so Home, End, ArrowLeft, and ArrowRight behave identically.
 */
export function nextTabIndex(
  key: string,
  index: number,
  count: number,
): number | null {
  if (count <= 0) return null;
  switch (key) {
    case "ArrowRight":
      return (index + 1) % count;
    case "ArrowLeft":
      return (index - 1 + count) % count;
    case "Home":
      return 0;
    case "End":
      return count - 1;
    default:
      return null;
  }
}
