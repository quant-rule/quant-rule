/**
 * Browser-native Print.
 *
 * Print opens the browser's print dialog over the current document. It never
 * renders or generates a PDF; the downloadable PDF is a server document.
 */

/** The minimal print surface, so the call is testable without a browser. */
export interface Printable {
  print(): void;
}

/** Open the browser print dialog for the current document. */
export function printDocument(target: Printable = window): void {
  target.print();
}
