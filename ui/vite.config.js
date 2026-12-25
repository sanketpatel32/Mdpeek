import { defineConfig } from "vite";
import solid from "@solidjs/vite-plugin";
import { viteSingleFile } from "vite-plugin-singlefile";
export default defineConfig({
  plugins: [solid(), viteSingleFile()],
  build: { target: "es2022" },
});
