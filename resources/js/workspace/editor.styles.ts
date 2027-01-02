import * as stylex from "@stylexjs/stylex"

import { tokens } from "@/styles/tokens.stylex"

export const styles = stylex.create({
  sectionLabel: {
    fontSize: 14,
    fontWeight: 600,
    lineHeight: 1.5,
    letterSpacing: "normal",
  },
  status: {
    color: tokens["--muted-foreground"],
    fontSize: 14,
    lineHeight: 1.5,
  },

  dialogTitle: {
    fontWeight: 500,
  },
  wrap: {
    overflowWrap: "anywhere",
  },
  form: {
    display: "flex",
    flexDirection: "column",
    minBlockSize: 0,
  },
  fields: {
    display: "grid",
    gridTemplateColumns: "minmax(0, 1fr)",
    gap: `calc(${tokens["--spacing"]} * 4)`,
  },
  section: {
    display: "grid",
    gridTemplateColumns: "minmax(0, 1fr)",
    gap: `calc(${tokens["--spacing"]} * 3)`,
    borderBlockStart: `1px solid ${tokens["--border"]}`,
    paddingBlockStart: `calc(${tokens["--spacing"]} * 4)`,
  },
  field: {
    display: "grid",
    minInlineSize: 0,
    gap: tokens["--spacing"],
  },
  captureText: {
    maxBlockSize: `calc(${tokens["--spacing"]} * 48)`,
    overflowY: "auto",
  },
  pair: {
    display: "grid",
    gridTemplateColumns: {
      default: "repeat(2, minmax(0, 1fr))",
      "@media (max-width: 480px)": "minmax(0, 1fr)",
    },
    alignItems: "end",
    gap: `calc(${tokens["--spacing"]} * 3)`,
  },
  labels: {
    border: 0,
    minInlineSize: 0,
  },
  checks: {
    display: "flex",
    flexWrap: "wrap",
    gap: `calc(${tokens["--spacing"]} * 2) calc(${tokens["--spacing"]} * 4)`,
    paddingBlockStart: `calc(${tokens["--spacing"]} * 2)`,
  },
  errors: {
    color: tokens["--destructive-foreground"],
    fontSize: "0.875rem",
    overflowWrap: "anywhere",
  },
  footer: {
    flexDirection: "row",
    flexWrap: "wrap",
    justifyContent: "flex-end",
    borderBlockStart: `1px solid ${tokens["--border"]}`,
    backgroundColor: tokens["--muted"],
  },
  dangerAction: {
    marginInlineEnd: "auto",
    flexBasis: {
      default: "auto",
      "@media (max-width: 480px)": "100%",
    },
  },
  results: {
    display: "grid",
    gridTemplateColumns: "minmax(0, 1fr)",
    gap: tokens["--spacing"],
    listStyle: "none",
  },
  result: {
    inlineSize: "100%",
    blockSize: "auto",
    minBlockSize: "2.25rem",
    flexWrap: "wrap",
    justifyContent: "flex-start",
    textAlign: "start",
    whiteSpace: "normal",
    overflowWrap: "anywhere",
    paddingBlock: tokens["--spacing"],
  },
  resultTitle: {
    flex: "1 1 8rem",
    minInlineSize: 0,
  },
  emptyResults: {
    padding: `calc(${tokens["--spacing"]} * 3)`,
    borderRadius: tokens["--radius-sm"],
    backgroundColor: tokens["--secondary"],
  },
  queryExample: {
    fontFamily: tokens["--font-mono"],
    overflowWrap: "anywhere",
  },
  memberList: {
    listStyle: "none",
  },
  memberRow: {
    display: "grid",
    gridTemplateColumns: "minmax(0, 1fr) auto",
    alignItems: "center",
    gap: `calc(${tokens["--spacing"]} * 3)`,
    borderBlockEnd: `1px solid ${tokens["--border"]}`,
    paddingBlock: `calc(${tokens["--spacing"]} * 3)`,
    ":first-child": { paddingBlockStart: 0 },
    ":last-child": { borderBlockEndWidth: 0, paddingBlockEnd: 0 },
  },
  memberName: {
    display: "flex",
    flexWrap: "wrap",
    alignItems: "center",
    gap: `calc(${tokens["--spacing"]} * 2)`,
  },
  memberForm: {
    display: "grid",
    gridTemplateColumns: {
      default: "minmax(0, 1fr) auto",
      "@media (max-width: 480px)": "minmax(0, 1fr)",
    },
    alignItems: "end",
    gap: `calc(${tokens["--spacing"]} * 3)`,
  },
})
