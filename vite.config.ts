import inertia from "@inertiajs/vite"
import babel from "@rolldown/plugin-babel"
import react from "@vitejs/plugin-react"
import { recommendedRules } from "@yopem-ui/oxlint-plugin"
import formatPreset from "@yopem/oxfmt-config/config"
import baseLint from "@yopem/oxlint-config"
import reactLint from "@yopem/oxlint-config/react"
import laravel from "laravel-vite-plugin"
import { createHash } from "node:crypto"
import { readFileSync } from "node:fs"
import { createRequire } from "node:module"
import { fileURLToPath } from "node:url"
import { diff } from "node:util"
import { VitePWA } from "vite-plugin-pwa"
import { defineConfig, lazyPlugins, loadEnv } from "vite-plus"
import { RolldownMagicString } from "vite/rolldown"

function inertiaWithSourceMaps() {
  const plugin = inertia({ ssr: { host: "127.0.0.1" } })
  const transform = plugin.transform
  if (typeof transform !== "function") return plugin

  // Inertia 3.8 inserts the page resolver and SSR bootstrap without a map.
  plugin.transform = async function (code, id, options) {
    const result = await transform.call(this, code, id, options)
    if (typeof result !== "string") return result

    const source = new RolldownMagicString(code)
    let offset = 0
    const boundary = /\b|(?<=\n)/
    for (const [change, text] of diff(
      result.split(boundary),
      code.split(boundary),
    )) {
      if (change === 1) {
        source.appendLeft(offset, text)
      } else {
        if (change === -1) source.remove(offset, offset + text.length)
        offset += text.length
      }
    }
    const map = source.generateMap({
      source: id,
      hires: true,
      includeContent: true,
    })
    return { code: result, map: map.toString() }
  }
  return plugin
}

const offlineFallback = "offline.html"
const source = fileURLToPath(new URL("./resources/js", import.meta.url))
const stylexPlugins = [
  [
    "@stylexjs/babel-plugin",
    {
      aliases: { "@/*": [`${source}/*`] },
      dev: process.env.NODE_ENV !== "production",
      runtimeInjection: false,
      treeshakeCompensation: true,
      unstable_moduleResolution: { type: "commonJS" },
    },
  ],
] satisfies NonNullable<NonNullable<Parameters<typeof babel>[0]>["plugins"]>

const require = createRequire(import.meta.url)
const stylexPostcss = require("@stylexjs/postcss-plugin")({
  cwd: fileURLToPath(new URL(".", import.meta.url)),
  include: ["resources/js/**/*.{js,jsx,ts,tsx}"],
  babelConfig: {
    babelrc: false,
    parserOpts: { plugins: ["typescript", "jsx"] },
    plugins: stylexPlugins,
  },
  useCSSLayers: true,
})

if (typeof stylexPostcss?.postcssPlugin !== "string")
  throw new Error("Invalid StyleX PostCSS plugin")

const config = defineConfig({
  lint: {
    ...baseLint,
    plugins: [...baseLint.plugins, ...reactLint.plugins],
    jsPlugins: [
      ...baseLint.jsPlugins,
      ...reactLint.jsPlugins,
      { name: "yopem-ui", specifier: "@yopem-ui/oxlint-plugin" },
    ],
    rules: {
      ...reactLint.rules,
      ...recommendedRules,
      "yopem-ui/no-raw-stylex-colors": "error",
    },
    overrides: [
      // Keep React and UI checks active on files that only the base preset skips.
      {
        files: ["**/*"],
        // Override globs match files, not their parent directories.
        excludeFiles: (baseLint.ignorePatterns ?? []).flatMap(
          (pattern: string) => [pattern, `${pattern}/**`],
        ),
        rules: baseLint.rules,
      },
      ...(baseLint.overrides ?? []),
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
      "public/**",
      "bootstrap/ssr/**",
      "storage/**",
      "target/**",
    ],
    options: {
      ...baseLint.options,
      denyWarnings: true,
      typeAware: true,
      typeCheck: true,
    },
  },
  fmt: {
    ...formatPreset,
    ignorePatterns: [
      ...(formatPreset.ignorePatterns ?? []),
      "**/*.md",
      "resources/views/**",
    ],
  },
  plugins: lazyPlugins(() => [
    babel({ plugins: stylexPlugins }),

    laravel({
      input: ["resources/js/app.tsx", "resources/js/pages/status.tsx"],
      refresh: ["resources/views/**"],
      // The Rust server uses HTTP by default.
      detectTls: false,
    }),
    inertiaWithSourceMaps(),
    react(),
    VitePWA({
      outDir: "public",
      manifest: false,
      injectRegister: false,
      workbox: {
        inlineWorkboxRuntime: true,
        cleanupOutdatedCaches: true,
        clientsClaim: true,
        globPatterns: [
          "build/assets/**/*.{js,css,woff2}",
          "build/manifest.json",
          "icons/favicon.svg",
        ],
        manifestTransforms: [
          (entries) => {
            const views = createHash("sha256")
            for (const name of [offlineFallback, "status.html", "icons.html"]) {
              views.update(
                readFileSync(
                  new URL(`./resources/views/${name}`, import.meta.url),
                ),
              )
            }
            const viewRevision = views.digest("hex")

            // Laravel adds asset URLs to the view. Track both inputs in its revision.
            return {
              manifest: entries.map((entry) =>
                entry.url === "build/manifest.json"
                  ? {
                      ...entry,
                      url: offlineFallback,
                      revision: `${entry.revision}-${viewRevision}`,
                    }
                  : entry,
              ),
            }
          },
        ],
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
            options: {
              precacheFallback: { fallbackURL: `/${offlineFallback}` },
            },
          },
        ],
      },
    }),
  ]),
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
            {
              name: "inertia",
              test: /node_modules\/@inertiajs\//,
            },
          ],
        },
      },
    },
  },
  resolve: { alias: { "@": source } },
  css: { postcss: { plugins: [stylexPostcss] } },
})

export default defineConfig(({ command, mode }) => {
  const env = loadEnv(mode, process.cwd(), "PUBLIC_")

  return {
    ...config,
    envPrefix: "PUBLIC_",
    define: {
      __PWA_ENABLED__: command === "build" && mode !== "test",
      __ANALYTICS_CONFIG__: JSON.stringify({
        enabled: env.PUBLIC_ANALYTICS_ENABLED ?? "",
        privacyUrl: env.PUBLIC_ANALYTICS_PRIVACY_URL ?? "",
        gaId: env.PUBLIC_GA_MEASUREMENT_ID ?? "",
        umamiId: env.PUBLIC_UMAMI_WEBSITE_ID ?? "",
        umamiScript: env.PUBLIC_UMAMI_SCRIPT_URL ?? "",
      }),
    },
  }
})
