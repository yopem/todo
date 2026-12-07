import "./styles/styles.css"
import "@fontsource-variable/geist"
import "@fontsource-variable/geist-mono"
import { createInertiaApp, router } from "@inertiajs/react"

import { ErrorPage } from "./pages/error"
import { TaskComments } from "./pages/task-comments"
import { Workspace } from "./pages/workspace"
import { Workspaces } from "./pages/workspaces"
import { ThemeProvider } from "./themes/theme-provider"

void createInertiaApp({
  withApp: (app) => (
    <ThemeProvider storageKey="todo-theme">{app}</ThemeProvider>
  ),
  resolve(name) {
    if (name === "workspace") return Workspace

    if (name === "error") return ErrorPage

    if (name === "task-comments") return TaskComments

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
