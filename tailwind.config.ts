import type { Config } from "tailwindcss";

export default {
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        luna: {
          bg: "#0b0e14",
          surface: "#121722",
          border: "#1f2737",
          accent: "#38bdf8",
          ok: "#34d399",
          warn: "#fbbf24",
          danger: "#f87171",
        },
      },
    },
  },
  plugins: [],
} satisfies Config;
