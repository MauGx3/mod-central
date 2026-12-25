import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**"] },
  },
  // scripts/ tests use node:test and run separately (see package.json).
  test: { environment: "jsdom", include: ["src/**/*.test.{ts,tsx}"] },
});
