import { Form, Head } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"

import { ThemeSwitcher } from "@/components/theme-switcher"
import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Heading } from "@/components/ui/heading"
import { HStack } from "@/components/ui/hstack"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"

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
        <Form method="post" action="/login" resetOnError={["password"]}>
          {({ errors, processing }) => (
            <Stack>
              <Stack>
                <Label htmlFor="login-email">Email</Label>
                <Input
                  id="login-email"
                  name="email"
                  type="email"
                  autoComplete="username"
                  required
                />
              </Stack>
              <Stack>
                <Label htmlFor="login-password">Password</Label>
                <Input
                  id="login-password"
                  name="password"
                  type="password"
                  autoComplete="current-password"
                  required
                />
              </Stack>
              {(errors.email ?? errors.password) && (
                <Text role="alert">{errors.email ?? errors.password}</Text>
              )}
              <Button type="submit" disabled={processing}>
                Sign in
              </Button>
            </Stack>
          )}
        </Form>
      </Stack>
    </Box>
  )
}
