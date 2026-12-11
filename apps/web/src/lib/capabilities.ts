/**
 * The browser's command coverage and trader-first navigation.
 *
 * The shell registry is the command surface; this table names the screen and
 * control that reaches each command's use case in the browser. The parity test
 * compares it with the shared command fixture, so a command added to the shell
 * without a browser control fails the suite instead of drifting silently.
 *
 * `help` is the one presentation-only command; the browser renders the
 * reference from this same table.
 */

import { NAVIGATION } from "./generated/contract";

/** One navigation group in the browser sidebar. */
export const GROUPS = NAVIGATION.groups;

/** One screen in the browser client. */
export const SECTIONS = NAVIGATION.screens;

/** The id of one browser screen. */
export type Section = (typeof SECTIONS)[number]["id"];
