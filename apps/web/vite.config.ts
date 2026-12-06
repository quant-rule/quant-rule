import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

// The gateway serves the built assets at the same origin as the API. In
// development Vite proxies /api so the client needs no CORS configuration.
export default defineConfig({
  plugins: [svelte()],
  // The chart fixture host is a test seam. The release build leaves the flag
  // unset, so the branch and its dynamic import are removed from the bundle.
  define: {
    __FIXTURE_HOST__: JSON.stringify(process.env.VITE_FIXTURE_HOST === "1"),
  },
  server: {
    proxy: {
      "/api": "http://localhost:8080",
    },
  },
});
