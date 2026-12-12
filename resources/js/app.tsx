import "./styles/styles.css"
import "@fontsource-variable/geist"
import "@fontsource-variable/geist-mono"
import { createInertiaApp, router } from "@inertiajs/react"

import { AnalyticsConsent } from "./components/analytics-consent"
import { registerAnalytics } from "./lib/analytics"
import { registerPwa } from "./lib/register-pwa"
import { ErrorPage } from "./pages/error"
import { Workspace } from "./pages/workspace"
import { Workspaces } from "./pages/workspaces"
import { ThemeProvider } from "./themes/theme-provider"

registerPwa()

registerAnalytics()

void createInertiaApp({
  nonce: globalThis.document?.querySelector<HTMLMetaElement>(
    'meta[property="csp-nonce"]',
  )?.nonce,
  withApp: (app) => (
    <ThemeProvider storageKey="todo-theme">
      {app}
      <AnalyticsConsent />
    </ThemeProvider>
  ),
  resolve(name) {
    if (name === "workspace") return Workspace

    if (name === "error") return ErrorPage

    if (name === "workspaces") return Workspaces

    throw new Error(`Unknown Inertia page: ${name}`)
  },
  serverHead: true,
  progress: {
    color: "#2563eb",
  },
})

if (import.meta.hot) {
  globalThis.document?.addEventListener("laravel:restarted", (event) => {
    event.preventDefault()
    router.reload()
  })
}
