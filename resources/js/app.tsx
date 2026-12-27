import "./styles/styles.css"
import "@fontsource-variable/geist"
import "@fontsource-variable/geist-mono"
import { CSPProvider } from "@base-ui/react/csp-provider"
import { createInertiaApp, router } from "@inertiajs/react"

import { AnalyticsConsent } from "./components/analytics-consent"
import { ServiceWorkerUpdateDialog } from "./components/service-worker-update-dialog"
import { registerAnalytics } from "./lib/analytics"
import { registerServiceWorker } from "./lib/register-service-worker"
import { ErrorPage } from "./pages/error"
import { Welcome } from "./pages/welcome"
import { Workspace } from "./pages/workspace"
import { Workspaces } from "./pages/workspaces"
import { ThemeProvider } from "./themes/theme-provider"

registerServiceWorker()

registerAnalytics()

const nonce = globalThis.document?.querySelector<HTMLMetaElement>(
  'meta[property="csp-nonce"]',
)?.nonce

void createInertiaApp({
  nonce,
  withApp: (app) => (
    <CSPProvider nonce={nonce} disableStyleElements>
      <ThemeProvider storageKey="todo-theme">
        {app}
        <AnalyticsConsent />
        <ServiceWorkerUpdateDialog />
      </ThemeProvider>
    </CSPProvider>
  ),
  resolve(name) {
    if (name === "welcome") return Welcome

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
