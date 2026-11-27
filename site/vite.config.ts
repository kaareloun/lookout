import tailwindcss from "@tailwindcss/vite";
import { tanstackStart } from "@tanstack/react-start/plugin/vite";
import viteReact from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import tsConfigPaths from "vite-tsconfig-paths";

export default defineConfig({
  server: { port: 3017, strictPort: true },
  plugins: [
    tsConfigPaths({ projects: ["./tsconfig.json"] }),
    // Every page is rendered to static HTML at build time. The server only serves files.
    tanstackStart({ prerender: { enabled: true, crawlLinks: true, failOnError: true } }),
    viteReact(),
    tailwindcss(),
  ],
});
