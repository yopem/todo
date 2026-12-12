import { Link, router } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import {
  LayoutGridIcon,
  LogOutIcon,
  MonitorIcon,
  UserRoundIcon,
  UsersIcon,
} from "lucide-react"

import { Button } from "@/components/ui/button"
import {
  Menu,
  MenuGroup,
  MenuGroupLabel,
  MenuItem,
  MenuLinkItem,
  MenuPopup,
  MenuRadioGroup,
  MenuRadioItem,
  MenuSeparator,
  MenuSub,
  MenuSubPopup,
  MenuSubTrigger,
  MenuTrigger,
  menuSlotStyles,
} from "@/components/ui/menu"
import { Text } from "@/components/ui/text"
import { useEventCallback } from "@/hooks/use-event-callback"
import { useTheme } from "@/themes/theme-provider"

const styles = stylex.create({
  panel: { inlineSize: "min(13rem, calc(100vw - 2rem))" },
})

export function UserMenu({
  accountName,
  workspaceName,
  authEnabled,
  onMembers,
}: {
  accountName: string | null
  workspaceName: string
  authEnabled: boolean
  onMembers?: () => void
}) {
  const { theme, setTheme } = useTheme()
  const { className: iconClassName } = stylex.props(menuSlotStyles.icon)

  const selectSystem = useEventCallback(() => setTheme("system"))

  const selectLight = useEventCallback(() => setTheme("light"))

  const selectDark = useEventCallback(() => setTheme("dark"))

  return (
    <Menu>
      <MenuTrigger
        aria-label="User menu"
        render={<Button size="icon" variant="ghost" />}
      >
        <UserRoundIcon size={16} aria-hidden="true" />
      </MenuTrigger>
      <MenuPopup align="end" sideOffset={4} xstyle={styles.panel}>
        <MenuGroup>
          <MenuGroupLabel>
            <Text variant="label" size="small">
              {accountName ?? workspaceName}
            </Text>
            {accountName && (
              <Text tone="muted" size="small">
                {workspaceName}
              </Text>
            )}
          </MenuGroupLabel>
          <MenuSeparator />
          <MenuLinkItem render={<Link href="/workspaces" />}>
            <LayoutGridIcon className={iconClassName} aria-hidden="true" />{" "}
            Workspaces
          </MenuLinkItem>
          {onMembers && (
            <MenuItem onClick={onMembers}>
              <UsersIcon className={iconClassName} aria-hidden="true" /> Members
            </MenuItem>
          )}
          <MenuSub>
            <MenuSubTrigger>
              <MonitorIcon className={iconClassName} aria-hidden="true" />{" "}
              Appearance
            </MenuSubTrigger>
            <MenuSubPopup>
              <MenuRadioGroup aria-label="Theme" value={theme}>
                <MenuRadioItem value="system" onClick={selectSystem}>
                  System
                </MenuRadioItem>
                <MenuRadioItem value="light" onClick={selectLight}>
                  Light
                </MenuRadioItem>
                <MenuRadioItem value="dark" onClick={selectDark}>
                  Dark
                </MenuRadioItem>
              </MenuRadioGroup>
            </MenuSubPopup>
          </MenuSub>
        </MenuGroup>
        {authEnabled && (
          <>
            <MenuSeparator />
            <MenuItem onClick={signOut}>
              <LogOutIcon className={iconClassName} aria-hidden="true" /> Log
              out
            </MenuItem>
          </>
        )}
      </MenuPopup>
    </Menu>
  )
}

function signOut() {
  router.post("/auth/logout")
}
