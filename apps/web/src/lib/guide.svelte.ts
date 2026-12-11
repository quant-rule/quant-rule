/**
 * The one open/closed state of the panel guide drawer.
 *
 * The top bar opens the guide for the current screen; every panel header opens
 * its own entry. Keeping the state here means a panel button does not need a
 * prop drilled from `App.svelte`, and the drawer reads the same panel id the
 * guide table is keyed by.
 */
export const guide = $state({
  panel: "overview",
  open: false,
});

/** Open the guide for one panel id. */
export function openGuide(panel: string): void {
  guide.panel = panel;
  guide.open = true;
}

/** Close the guide without changing the selected panel. */
export function closeGuide(): void {
  guide.open = false;
}
