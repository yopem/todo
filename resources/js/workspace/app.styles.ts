import * as stylex from "@stylexjs/stylex"

import { themeMarker, tokens } from "@/styles/tokens.stylex"

export const styles = stylex.create({
  accent: (color: string) => ({ color }),

  control: {
    cursor: "pointer",
    outline: {
      default: null,
      ":focus-visible": `2px solid ${tokens["--ring"]}`,
    },
    outlineOffset: {
      default: null,
      ":focus-visible": "2px",
    },
  },
  shell: {
    minHeight: "100dvh",
    display: "grid",
    backgroundColor: {
      default: tokens["--muted"],
      [stylex.when.ancestor('[data-theme="dark"]', themeMarker)]:
        tokens["--background"],
    },
    padding: {
      default: `calc(${tokens["--spacing"]} * 2)`,
      "@media (max-width: 720px)": 0,
    },
    gridTemplateColumns: {
      default: "14.5rem minmax(0, 1fr)",
      "@media (max-width: 720px)": "minmax(0, 1fr)",
    },
  },
  shellCollapsed: {
    gridTemplateColumns: "minmax(0, 1fr)",
  },
  skipLink: {
    position: "fixed",
    zIndex: 20,
    inset: "8px auto auto 8px",
    padding: "8px 12px",
    background: tokens["--background"],
    borderRadius: "6px",
    transform: {
      default: "translateY(-150%)",
      ":focus": "translateY(0)",
    },
  },
  main: {
    minWidth: 0,
    backgroundColor: tokens["--card"],
    border: {
      default: `1px solid ${tokens["--border"]}`,
      "@media (max-width: 720px)": 0,
    },
    borderRadius: {
      default: tokens["--radius-lg"],
      "@media (max-width: 720px)": 0,
    },
  },
  toolbar: {
    borderBlockEnd: `1px solid ${tokens["--sidebar-border"]}`,
  },
  gutter: {
    maxInlineSize: "80rem",
    paddingInline: {
      default: `calc(${tokens["--spacing"]} * 8)`,
      "@media (max-width: 720px)": `calc(${tokens["--spacing"]} * 4)`,
    },
  },
  bar: {
    display: "flex",
    justifyContent: "space-between",
    gap: `calc(${tokens["--spacing"]} * 3)`,
    alignItems: "center",
    minBlockSize: "3.5rem",
  },
  sidebarToggle: {
    flexShrink: 0,
  },
  location: {
    display: "flex",
    alignItems: "center",
    gap: `calc(${tokens["--spacing"]} * 2)`,
    minWidth: 0,
    color: tokens["--muted-foreground"],
    fontSize: "0.875rem",
  },
  tools: {
    display: "flex",
    flexShrink: 0,
    alignItems: "center",
    gap: "4px",
  },
  locationName: {
    color: tokens["--foreground"],
    fontWeight: 500,
    overflow: "hidden",
    whiteSpace: "nowrap",
    textOverflow: "ellipsis",
  },
  locationIcon: {
    flexShrink: 0,
    display: {
      default: null,
      "@media (max-width: 720px)": "none",
    },
  },
  layoutSwitch: {
    display: "flex",
    flexWrap: "wrap",
    inlineSize: "fit-content",
    maxInlineSize: "100%",
    marginBlockEnd: `calc(${tokens["--spacing"]} * 4)`,
    padding: "3px",
    gap: "3px",
    borderRadius: "10px",
    background: tokens["--sidebar"],
  },
  content: {
    paddingBlock: {
      default: `calc(${tokens["--spacing"]} * 8)`,
      "@media (max-width: 720px)": `calc(${tokens["--spacing"]} * 5)`,
    },
  },
  headingRow: {
    display: "flex",
    justifyContent: "space-between",
    alignItems: {
      default: "center",
      "@media (max-width: 720px)": "flex-start",
    },
    gap: {
      default: "20px",
      "@media (max-width: 720px)": "12px",
    },
    paddingBlockEnd: `calc(${tokens["--spacing"]} * 6)`,
    flexWrap: {
      default: null,
      "@media (max-width: 720px)": "wrap",
    },
  },
  title: {
    display: "flex",
    alignItems: "center",
    gap: `calc(${tokens["--spacing"]} * 2)`,
    fontSize: "1.5rem",
    fontWeight: 500,
    overflowWrap: "anywhere",
  },
  titleIcon: {
    flexShrink: 0,
  },
  subtitle: {
    marginBlockStart: tokens["--spacing"],
  },
  actions: {
    display: "flex",
    flexWrap: "wrap",
    justifyContent: "end",
    gap: "8px",
    flexShrink: 0,
  },
  body: {
    display: "grid",
    gap: "24px",
  },
  todayBody: {
    gridTemplateColumns: {
      default: "minmax(0, 1fr) 274px",
      "@media (max-width: 1120px)": "minmax(0, 1fr)",
    },
    alignItems: "start",
  },
  summary: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    color: tokens["--muted-foreground"],
    padding: "11px 1px 13px",
    borderBottom: `1px solid ${tokens["--sidebar-border"]}`,
    fontSize: "0.875rem",
  },
  summaryRow: {
    display: "flex",
    alignItems: "center",
    gap: "8px",
  },
  summaryTitle: {
    color: tokens["--foreground"],
  },
  week: {
    border: `1px solid ${tokens["--sidebar-border"]}`,
    background: tokens["--card"],
    borderRadius: tokens["--radius"],
    maxWidth: {
      default: null,
      "@media (max-width: 1120px)": "345px",
    },
  },
  weekHeader: {
    display: "flex",
    alignItems: "center",
    gap: "8px",
    padding: "15px 15px 11px",
    color: tokens["--primary"],
  },
  weekTitle: {
    fontWeight: 500,
    fontSize: "0.875rem",
    color: tokens["--foreground"],
  },
  weekDays: {
    display: "grid",
    gridTemplateColumns: "repeat(7, 1fr)",
    gap: "2px",
    padding: "0 10px 11px",
  },
  weekDay: {
    display: "grid",
    justifyItems: "center",
    gap: "4px",
    padding: "4px 0",
    borderRadius: "6px",
    color: {
      default: tokens["--muted-foreground"],
      ":hover": tokens["--primary"],
    },
    fontSize: "10px",
    background: {
      default: null,
      ":hover": tokens["--sidebar-accent"],
    },
  },
  weekDate: {
    fontSize: "0.875rem",
    color: tokens["--foreground"],
  },
  weekDot: {
    borderRadius: "100%",
    width: "4px",
    height: "4px",
  },
  scheduledDot: {
    background: tokens["--primary"],
  },
  weekFooter: {
    display: "flex",
    justifyContent: "space-between",
    alignItems: "center",
    minHeight: "41px",
    padding: "1px 8px 1px 15px",
    borderTop: `1px solid ${tokens["--sidebar-border"]}`,
    color: tokens["--muted-foreground"],
    fontSize: "11px",
  },
  errors: {
    color: tokens["--priority-1"],
    marginBottom: "8px",
    fontSize: "0.875rem",
  },
  locationHint: {
    display: {
      default: null,
      "@media (max-width: 720px)": "none",
    },
  },
  layoutIcon: {
    display: {
      default: null,
      "@media (max-width: 410px)": "none",
    },
  },
})
