/**
 * The one toast queue.
 *
 * A mutation that succeeds or fails says so once, in one place, with a live
 * region so a screen reader hears it. A toast is presentation only: it never
 * carries a result that the record does not also hold.
 */

export type ToastTone = "ok" | "error" | "info";

/** One toast message. */
export interface Toast {
  readonly id: number;
  readonly tone: ToastTone;
  readonly message: string;
}

let nextId = 1;
let items = $state<Toast[]>([]);

/** The current toasts, oldest first. */
export function toasts(): readonly Toast[] {
  return items;
}

/** Show one toast; it dismisses itself after a few seconds. */
export function notify(message: string, tone: ToastTone = "info"): void {
  const toast: Toast = { id: nextId, tone, message };
  nextId += 1;
  items = [...items, toast];
  setTimeout(() => dismiss(toast.id), 6000);
}

/** Remove one toast. */
export function dismiss(id: number): void {
  items = items.filter((toast) => toast.id !== id);
}
