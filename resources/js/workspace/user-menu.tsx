import { Link, router } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import {
  LayoutGridIcon,
  LogInIcon,
  LogOutIcon,
  MonitorIcon,
  UserRoundIcon,
  UsersIcon,
} from "lucide-react"
import { useRef, useState } from "react"

import { Button } from "@/components/ui/button"
import {
  Dialog,
  DialogDescription,
  DialogHeader,
  DialogPanel,
  DialogPopup,
  DialogTitle,
} from "@/components/ui/dialog"
import { HStack } from "@/components/ui/hstack"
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
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"
import { useEventCallback } from "@/hooks/use-event-callback"
import { useTheme } from "@/themes/theme-provider"

const styles = stylex.create({
  panel: { inlineSize: "min(13rem, calc(100vw - 2rem))" },
})

export function UserMenu({
  accountName,
  accountEmail,
  workspaceName,
  signedIn = false,
  signInHref,
  onMembers,
}: {
  accountName?: string | null
  accountEmail?: string | null
  workspaceName?: string
  signedIn?: boolean
  signInHref?: "/auth/login"
  onMembers?: () => void
}) {
  const { theme, setTheme } = useTheme()
  const { className: iconClassName } = stylex.props(menuSlotStyles.icon)
  const [accountOpen, setAccountOpen] = useState(false)
  const accountTrigger = useRef<HTMLButtonElement>(null)
  const openAccount = useEventCallback(() => setAccountOpen(true))

  const selectSystem = useEventCallback(() => setTheme("system"))
  const selectLight = useEventCallback(() => setTheme("light"))
  const selectDark = useEventCallback(() => setTheme("dark"))

  const displayName = accountName?.trim()
  const name = displayName?.length ? displayName : "Your account"

  return (
    <Dialog open={accountOpen} onOpenChange={setAccountOpen}>
      <Menu>
        <MenuTrigger
          ref={accountTrigger}
          aria-label="User menu"
          render={<Button size="icon" variant="ghost" />}
        >
          <UserRoundIcon size={16} aria-hidden="true" />
        </MenuTrigger>
        <MenuPopup align="end" sideOffset={4} xstyle={styles.panel}>
          <MenuGroup>
            {(signedIn || workspaceName) && (
              <>
                <MenuGroupLabel>
                  <Stack>
                    {signedIn && (
                      <Text variant="label" size="small">
                        {name}
                      </Text>
                    )}
                    {signedIn && accountEmail && (
                      <Text tone="muted" size="small">
                        {accountEmail}
                      </Text>
                    )}
                    {workspaceName && (
                      <Text tone="muted" size="small">
                        {workspaceName}
                      </Text>
                    )}
                  </Stack>
                </MenuGroupLabel>
                <MenuSeparator />
              </>
            )}
            {workspaceName && (
              <MenuLinkItem render={<Link href="/workspaces" />}>
                <LayoutGridIcon className={iconClassName} aria-hidden="true" />{" "}
                Workspaces
              </MenuLinkItem>
            )}
            {onMembers && (
              <MenuItem onClick={onMembers}>
                <UsersIcon className={iconClassName} aria-hidden="true" />{" "}
                Members
              </MenuItem>
            )}
            {signedIn && (
              <MenuItem onClick={openAccount}>
                <UserRoundIcon className={iconClassName} aria-hidden="true" />{" "}
                Account details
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
          <MenuSessionActions signedIn={signedIn} signInHref={signInHref} />
        </MenuPopup>
      </Menu>
      {signedIn && (
        <DialogPopup finalFocus={accountTrigger}>
          <DialogHeader>
            <DialogTitle>Account details</DialogTitle>
            <DialogDescription>
              View your Yopem Accounts profile.
            </DialogDescription>
          </DialogHeader>
          <DialogPanel>
            <HStack>
              <UserRoundIcon size={32} aria-hidden="true" />
              <Stack>
                <Text variant="eyebrow">Signed in as</Text>
                <Text variant="label">{name}</Text>
                {accountEmail && (
                  <Text tone="muted" size="small">
                    {accountEmail}
                  </Text>
                )}
              </Stack>
            </HStack>
          </DialogPanel>
        </DialogPopup>
      )}
    </Dialog>
  )
}

export function MenuSessionActions({
  signedIn,
  signInHref,
}: {
  signedIn: boolean
  signInHref?: "/auth/login"
}) {
  const { className: iconClassName } = stylex.props(menuSlotStyles.icon)

  if (!signedIn && !signInHref) return null

  return (
    <>
      <MenuSeparator />
      {signedIn ? (
        <MenuItem onClick={signOut}>
          <LogOutIcon className={iconClassName} aria-hidden="true" /> Log out
        </MenuItem>
      ) : (
        <MenuLinkItem render={<a href={signInHref} aria-label="Sign in" />}>
          <LogInIcon className={iconClassName} aria-hidden="true" /> Sign in
        </MenuLinkItem>
      )}
    </>
  )
}

function signOut() {
  router.post("/auth/logout")
}
