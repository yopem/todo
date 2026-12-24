import * as stylex from "@stylexjs/stylex"
import {
  ArrowRightIcon,
  CalendarDaysIcon,
  InboxIcon,
  UsersIcon,
} from "lucide-react"
import { useId, useState } from "react"

import { BrandLogo } from "@/components/brand-logo"
import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Checkbox } from "@/components/ui/checkbox"
import { Heading } from "@/components/ui/heading"
import { HStack } from "@/components/ui/hstack"
import { Label } from "@/components/ui/label"
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"
import { tokens } from "@/styles/tokens.stylex"

const features = [
  {
    icon: InboxIcon,
    title: "Catch the little things",
    detail:
      "Save a task in your Inbox the moment you think of it. Sort it into a project when you have time.",
  },
  {
    icon: CalendarDaysIcon,
    title: "See the week ahead",
    detail:
      "Check Upcoming before you make plans. Set recurring tasks for routines like watering the herbs.",
  },
  {
    icon: UsersIcon,
    title: "Share the list",
    detail:
      "Invite people to a workspace so everyone can see what’s left to do and what’s already done.",
  },
]

const styles = stylex.create({
  page: {
    maxInlineSize: "74rem",
    marginInline: "auto",
    paddingInline: "clamp(1.25rem, 5vw, 4rem)",
  },
  bar: {
    display: "flex",
    justifyContent: "space-between",
    alignItems: "center",
    flexWrap: "wrap",
    gap: "1rem",
    paddingBlock: "1.5rem",
  },
  brand: {
    display: "flex",
    alignItems: "center",
    gap: "0.375rem",
    fontWeight: 600,
    fontSize: "1.25rem",
    letterSpacing: "-0.04em",
  },
  hero: {
    display: "grid",
    gridTemplateColumns: {
      default: "1fr 1fr",
      "@media (max-width: 48rem)": "1fr",
    },
    alignItems: "center",
    gap: "clamp(2rem, 5vw, 5rem)",
    paddingBlock: "clamp(3rem, 8vw, 7rem)",
  },

  title: {
    display: "block",
    fontSize: "clamp(3rem, 6.4vw, 5.5rem)",
    lineHeight: 1.02,
    letterSpacing: "-0.065em",
    fontWeight: 600,
    textWrap: "balance",
  },
  summary: {
    display: "block",
    maxInlineSize: "36ch",
    fontSize: "1.125rem",
    lineHeight: 1.55,
  },
  preview: {
    backgroundColor: tokens["--muted"],
    padding: "clamp(0.75rem, 3vw, 2rem)",
    borderRadius: tokens["--radius-lg"],
  },
  list: {
    display: "grid",
    padding: "clamp(1rem, 3vw, 2rem)",
    backgroundColor: tokens["--card"],
    border: `1px solid ${tokens["--border"]}`,
    borderRadius: tokens["--radius-md"],
    gap: "0.5rem",
  },
  row: {
    fontSize: "0.9375rem",
    lineHeight: 1.5,
    minBlockSize: "3rem",
    gap: "0.75rem",
    borderBottom: `1px solid ${tokens["--border"]}`,
    cursor: "pointer",
  },

  features: {
    display: "grid",
    gridTemplateColumns: {
      default: "repeat(3, 1fr)",
      "@media (max-width: 48rem)": "1fr",
    },
    gap: "2.5rem",
    borderBlock: `1px solid ${tokens["--border"]}`,
    paddingBlock: "3rem",
  },
  skip: {
    position: "absolute",
    top: { default: "-10rem", ":focus": "0" },
    backgroundColor: tokens["--background"],
  },
})

export function SampleTask({
  title,
  completed = false,
}: {
  title: string
  completed?: boolean
}) {
  const id = useId()
  const [checked, setChecked] = useState(completed)

  return (
    <Label render={<label htmlFor={id} {...stylex.props(styles.row)} />}>
      <Checkbox id={id} checked={checked} onCheckedChange={setChecked} />
      <Text tone={checked ? "muted" : "default"}>
        {checked ? <s>{title}</s> : title}
      </Text>
    </Label>
  )
}

export function Welcome({ loginUrl }: { loginUrl: string }) {
  return (
    <Box render={<div {...stylex.props(styles.page)} />}>
      <a href="#main" {...stylex.props(styles.skip)}>
        Skip to content
      </a>
      <Box render={<header {...stylex.props(styles.bar)} />}>
        <Box render={<div {...stylex.props(styles.brand)} />}>
          <BrandLogo />
          Todo
        </Box>
        <HStack>
          <Button
            variant="ghost"
            render={<a href="#features">How it works</a>}
          />
          <Button variant="outline" render={<a href={loginUrl}>Sign in</a>} />
        </HStack>
      </Box>
      <Box render={<main id="main" />}>
        <Box render={<div {...stylex.props(styles.hero)} />}>
          <Stack>
            <Heading
              render={
                <h1>
                  <span {...stylex.props(styles.title)}>
                    Make room for today.
                  </span>
                </h1>
              }
            />
            <Text tone="muted">
              <Box render={<span {...stylex.props(styles.summary)} />}>
                Put everything on your mind in one Inbox. Pick what matters
                today and give the rest a date for later.
              </Box>
            </Text>
            <HStack>
              <Button
                size="lg"
                render={
                  <a href={loginUrl}>
                    Get started <ArrowRightIcon aria-hidden="true" />
                  </a>
                }
              />
            </HStack>
          </Stack>
          <Box render={<div {...stylex.props(styles.preview)} />}>
            <Box
              render={<fieldset {...stylex.props(styles.list)} />}
              aria-label="Example day"
            >
              <Heading>Today</Heading>
              <SampleTask title="Water the herbs" completed />
              <SampleTask title="Send Maya the first draft" />
              <SampleTask title="Pick up fresh pasta" />
              <SampleTask title="Call Dad on the walk home" />
              <Text size="small" tone="muted">
                Try checking off a task. This sample resets on reload.
              </Text>
            </Box>
          </Box>
        </Box>
        <Box id="features" render={<div {...stylex.props(styles.features)} />}>
          {features.map(({ icon: Icon, title, detail }) => (
            <Stack key={title}>
              <Icon aria-hidden="true" />
              <Heading>{title}</Heading>
              <Text tone="muted">{detail}</Text>
            </Stack>
          ))}
        </Box>
      </Box>
      <Box render={<footer {...stylex.props(styles.bar)} />}>
        <Text tone="muted">Todo by Yopem</Text>
        <Button
          variant="ghost"
          render={<a href={loginUrl}>Sign in with Yopem Accounts</a>}
        />
      </Box>
    </Box>
  )
}
