import inertia from "@inertiajs/vite"
import babel from "@rolldown/plugin-babel"
import react from "@vitejs/plugin-react"
import oxfmtConfig from "@yopem/oxfmt-config/config"
import oxlintConfig from "@yopem/oxlint-config"
import laravel from "laravel-vite-plugin"
import { createRequire as yopemCreateRequire } from "node:module"
import { fileURLToPath as yopemFileURLToPath } from "node:url"
import { VitePWA } from "vite-plugin-pwa"
import { defineConfig } from "vite-plus"

const yopemSource = yopemFileURLToPath(
  new URL("./resources/js", import.meta.url),
)
const yopemBabelPlugins = [
  [
    "@stylexjs/babel-plugin",
    {
      aliases: { "@/*": [yopemSource + "/*"] },
      dev: process.env.NODE_ENV !== "production",
      runtimeInjection: false,
      treeshakeCompensation: true,
      unstable_moduleResolution: { type: "commonJS" },
    },
  ],
]
const yopemPostcssPlugin = yopemCreateRequire(import.meta.url)(
  "@stylexjs/postcss-plugin",
)({
  cwd: yopemFileURLToPath(new URL(".", import.meta.url)),
  include: ["resources/js/**/*.{js,jsx,ts,tsx}"],
  babelConfig: {
    babelrc: false,
    parserOpts: { plugins: ["typescript", "jsx"] },
    plugins: yopemBabelPlugins,
  },
  useCSSLayers: true,
})
if (typeof yopemPostcssPlugin?.postcssPlugin !== "string")
  throw new Error("Invalid StyleX PostCSS plugin")

const componentSources = [
  "@/components/ui/",
  "@registry/components/ui/",
  "@registry/providers/base-ui/components/ui/",
  "@registry/providers/ark-ui/components/ui/",
  "@yopem-ui/ui",
]

export default defineConfig({
  define: {
    __PWA_ENABLED__: JSON.stringify(process.env.NODE_ENV === "production"),
  },
  lint: {
    ...oxlintConfig,
    jsPlugins: [
      ...(oxlintConfig.jsPlugins ?? []),
      { name: "yopem-ui", specifier: "@yopem-ui/oxlint-plugin" },
    ],
    rules: {
      ...oxlintConfig.rules,
      "yopem-ui/enforce-styling-methods": ["error", { componentSources }],
      "yopem-ui/no-restyle": ["error", { componentSources }],
      "yopem-ui/no-raw-stylex-colors": "error",
      "yopem-ui/prefer-layout-primitives": "error",
      "yopem-ui/static-stylex": "error",
    },
    overrides: [
      ...(oxlintConfig.overrides ?? []),
      {
        files: ["resources/js/components/ui/**/*.{tsx,jsx}"],
        rules: {
          "yopem-ui/enforce-styling-methods": "off",
          "yopem-ui/no-restyle": "off",
          "yopem-ui/no-raw-stylex-colors": "off",
          "yopem-ui/prefer-layout-primitives": "off",
          "yopem-ui/static-stylex": "off",
        },
      },
    ],
    ignorePatterns: [
      ...(oxlintConfig.ignorePatterns ?? []),
      "public/**",
      "bootstrap/ssr/**",
      "storage/**",
      "target/**",
    ],
    options: {
      ...oxlintConfig.options,
      denyWarnings: true,
      typeAware: true,
      typeCheck: true,
    },
  },
  fmt: {
    ...oxfmtConfig,
    ignorePatterns: [
      ...(oxfmtConfig.ignorePatterns ?? []),
      "**/*.md",
      "resources/views/**",
    ],
  },
  plugins: [
    babel({ plugins: yopemBabelPlugins }),

    laravel({
      input: "resources/js/app.tsx",
      refresh: ["resources/views/**"],
      // The Rust server uses HTTP by default.
      detectTls: false,
    }),
    inertia({ ssr: { host: "127.0.0.1" } }),
    react(),
    VitePWA({
      outDir: "public",
      manifest: false,
      injectRegister: false,
      workbox: {
        inlineWorkboxRuntime: true,
        cleanupOutdatedCaches: true,
        clientsClaim: true,
        globPatterns: ["build/assets/**/*.{js,css,woff2}", "offline.html"],
        navigateFallback: null,
        runtimeCaching: [
          {
            urlPattern: ({ request, url, sameOrigin }) =>
              sameOrigin &&
              request.mode === "navigate" &&
              !request.headers.has("X-Inertia") &&
              !/^\/(?:api|auth)(?:\/|$)/.test(url.pathname) &&
              !url.pathname.endsWith(".ics"),
            handler: "NetworkOnly",
            options: { precacheFallback: { fallbackURL: "/offline.html" } },
          },
        ],
      },
    }),
  ],
  server: {
    host: "localhost",
    // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
    watch: { ignored: ["**/storage/**", "**/target/**"] },
  },

  build: {
    rolldownOptions: {
      output: {
        codeSplitting: {
          groups: [
            {
              name: "react-runtime",
              test: /node_modules\/(react|react-dom|scheduler)\//,
            },
          ],
        },
      },
    },
  },
  resolve: { alias: { "@": yopemSource } },
  css: { postcss: { plugins: [yopemPostcssPlugin] } },
})
