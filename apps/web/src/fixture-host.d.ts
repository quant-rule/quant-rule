/**
 * The build-time fixture-host flag.
 *
 * `vite.config.ts` defines it from `VITE_FIXTURE_HOST`; the release build folds
 * it to false so the chart fixture host is not shipped.
 */
declare const __FIXTURE_HOST__: boolean;
