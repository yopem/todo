import { Head, Link } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"

import { ThemeSwitcher } from "@/components/theme-switcher"
import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Heading } from "@/components/ui/heading"
import { HStack } from "@/components/ui/hstack"
import { Stack } from "@/components/ui/stack"

const styles = stylex.create({
  form: {
    inlineSize: "min(28rem, calc(100% - 2rem))",
    marginInline: "auto",
    marginBlock: "48px",
  },
})

export function Login() {
  return (
    <Box render={<main />}>
      <Head title="Sign in" />
      <Stack xstyle={styles.form}>
        <HStack>
          <Heading render={<h1 />}>Sign in to Todo</Heading>
          <ThemeSwitcher />
        </HStack>
        <Button render={<Link href="/auth/login" />}>
          Sign in with Yopem Accounts
        </Button>
      </Stack>
    </Box>
  )
}
