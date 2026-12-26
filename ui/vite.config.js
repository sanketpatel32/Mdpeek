import { defineConfig } from "vite";
import istanbul from "vite-plugin-istanbul";
import solid from "@solidjs/vite-plugin";
import { viteSingleFile } from "vite-plugin-singlefile";
export default defineConfig({
  plugins: [
    solid(),
    process.env.MDPEEK_COVERAGE &&
      istanbul({
        include: ["**/*.js", "**/*.jsx"],
        exclude: ["**/node_modules/**", "**/*.test.js"],
        extension: [".js", ".jsx"],
        forceBuildInstrument: true,
      }),
    viteSingleFile(),
  ],
  build: {
    sourcemap: process.env.MDPEEK_COVERAGE ? "hidden" : false,
    target: "es2022",
  },
});
