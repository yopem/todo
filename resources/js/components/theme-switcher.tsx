import { MoonIcon, SunIcon } from "lucide-react"

import { useEventCallback } from "@/hooks/use-event-callback"
import { useTheme } from "@/themes/theme-provider"

import { Button } from "./ui/button"

export function ThemeSwitcher() {
  const { resolvedTheme, setTheme } = useTheme()
  const dark = resolvedTheme === "dark"
  const next = dark ? "light" : "dark"
  const label = `Switch to ${next} theme`
  const Icon = dark ? SunIcon : MoonIcon

  const switchTheme = useEventCallback(() => setTheme(next))

  return (
    <Button
      variant="outline"
      size="icon"
      aria-label={label}
      title={label}
      onClick={switchTheme}
    >
      <Icon size={18} aria-hidden="true" />
    </Button>
  )
}
