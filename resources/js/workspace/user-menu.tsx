import { Link, router } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import { LayoutGrid, LogOut, Monitor, UserRound, Users } from "lucide-react"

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
import { useTheme } from "@/themes/theme-provider"

const styles = stylex.create({
  panel: { inlineSize: "min(14rem, calc(100vw - 2rem))" },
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

  return (
    <Menu>
      <MenuTrigger
        aria-label="User menu"
        render={<Button size="icon" variant="outline" />}
      >
        <UserRound size={18} aria-hidden="true" />
      </MenuTrigger>
      <MenuPopup align="end" sideOffset={8} xstyle={styles.panel}>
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
            <LayoutGrid className={iconClassName} aria-hidden="true" />{" "}
            Workspaces
          </MenuLinkItem>
          {onMembers && (
            <MenuItem onClick={onMembers}>
              <Users className={iconClassName} aria-hidden="true" /> Members
            </MenuItem>
          )}
          <MenuSub>
            <MenuSubTrigger>
              <Monitor className={iconClassName} aria-hidden="true" />{" "}
              Appearance
            </MenuSubTrigger>
            <MenuSubPopup>
              <MenuRadioGroup aria-label="Theme" value={theme}>
                <MenuRadioItem
                  value="system"
                  onClick={() => setTheme("system")}
                >
                  System
                </MenuRadioItem>
                <MenuRadioItem value="light" onClick={() => setTheme("light")}>
                  Light
                </MenuRadioItem>
                <MenuRadioItem value="dark" onClick={() => setTheme("dark")}>
                  Dark
                </MenuRadioItem>
              </MenuRadioGroup>
            </MenuSubPopup>
          </MenuSub>
        </MenuGroup>
        {authEnabled && (
          <>
            <MenuSeparator />
            <MenuItem onClick={() => router.post("/auth/logout")}>
              <LogOut className={iconClassName} aria-hidden="true" /> Sign out
            </MenuItem>
          </>
        )}
      </MenuPopup>
    </Menu>
  )
}
