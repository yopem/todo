import { useSyncExternalStore } from "react"

function subscribe() {
  return () => undefined
}

function browserSnapshot() {
  return true
}

function serverSnapshot() {
  return false
}

export function useBrowserReady() {
  return useSyncExternalStore(subscribe, browserSnapshot, serverSnapshot)
}
