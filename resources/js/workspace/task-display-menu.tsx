import { Fragment } from "react"

import { Button } from "@/components/ui/button"
import {
  Menu,
  MenuGroup,
  MenuGroupLabel,
  MenuPopup,
  MenuRadioGroup,
  MenuRadioItem,
  MenuSeparator,
  MenuTrigger,
} from "@/components/ui/menu"

import type { View } from "./domain"

import { taskDisplayFields, type TaskDisplay } from "./task-display"

const groups = [
  { field: "sort", label: "Sort by", defaultLabel: "Default order" },
  { field: "group", label: "Group by", defaultLabel: "Default groups" },
] as const

export function TaskDisplayMenu({
  view,
  display,
  onChange,
}: {
  view: View
  display: TaskDisplay
  onChange: (display: TaskDisplay) => void
}) {
  const fields = taskDisplayFields(view)

  return (
    <Menu>
      <MenuTrigger render={<Button variant="outline" size="sm" />}>
        Display
      </MenuTrigger>
      <MenuPopup align="end" sideOffset={4}>
        {groups.map(({ field, label, defaultLabel }) => (
          <Fragment key={field}>
            {field === "group" && <MenuSeparator />}
            <MenuGroup>
              <MenuGroupLabel>{label}</MenuGroupLabel>
              <MenuRadioGroup value={display[field]}>
                {[
                  { value: "default", label: defaultLabel } as const,
                  ...fields,
                ].map((option) => (
                  <MenuRadioItem
                    key={option.value}
                    value={option.value}
                    onClick={() =>
                      onChange({ ...display, [field]: option.value })
                    }
                  >
                    {option.label}
                  </MenuRadioItem>
                ))}
              </MenuRadioGroup>
            </MenuGroup>
          </Fragment>
        ))}
      </MenuPopup>
    </Menu>
  )
}
