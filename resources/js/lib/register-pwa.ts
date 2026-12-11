declare const __PWA_ENABLED__: boolean

export function registerPwa() {
  if (
    !__PWA_ENABLED__ ||
    typeof window === "undefined" ||
    !("serviceWorker" in navigator)
  )
    return

  function afterLoad() {
    void navigator.serviceWorker
      .register("/sw.js")
      .then(watchForUpdates)
      .catch(() => {
        console.warn("Service worker registration failed")
      })
  }

  if (document.readyState === "complete") afterLoad()
  else window.addEventListener("load", afterLoad, { once: true })
}

function watchForUpdates(registration: ServiceWorkerRegistration) {
  function offerUpdate() {
    const worker = registration.waiting

    if (worker && window.confirm("A new version is available. Reload now?")) {
      navigator.serviceWorker.addEventListener(
        "controllerchange",
        () => {
          window.location.reload()
        },
        { once: true },
      )
      worker.postMessage({ type: "SKIP_WAITING" })
    }
  }

  offerUpdate()
  registration.addEventListener("updatefound", () => {
    const worker = registration.installing

    worker?.addEventListener("statechange", () => {
      if (worker.state === "installed" && navigator.serviceWorker.controller) {
        offerUpdate()
      }
    })
  })
}
