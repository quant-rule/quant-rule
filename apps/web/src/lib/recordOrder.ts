/** The contract's deterministic table order for records the shell also sorts. */

/** Order datasets by `data_version`, ascending. */
export function byDataVersion<T extends { data_version: string }>(
  left: T,
  right: T,
): number {
  return left.data_version < right.data_version
    ? -1
    : left.data_version > right.data_version
      ? 1
      : 0;
}

/** Order packs by `pack_id`, ascending. */
export function byPackId<T extends { pack_id: string }>(
  left: T,
  right: T,
): number {
  return left.pack_id < right.pack_id ? -1 : left.pack_id > right.pack_id ? 1 : 0;
}
