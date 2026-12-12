import type { KeyboardEvent } from "react"

import { Link } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import {
  CalendarDaysIcon,
  CalendarRangeIcon,
  CircleCheckIcon,
  FilePenLineIcon,
  Trash2Icon,
  FlagIcon,
  FilterIcon,
  HashIcon,
  InboxIcon,
  PanelLeftCloseIcon,
  PlusIcon,
  SearchIcon,
  TagIcon,
  CalendarX2Icon,
} from "lucide-react"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Heading } from "@/components/ui/heading"
import { ScrollArea } from "@/components/ui/scroll-area"
import { Stack } from "@/components/ui/stack"
import { useBrowserReady } from "@/hooks/use-browser-ready"
import { useEventCallback } from "@/hooks/use-event-callback"

import type { View, WorkspaceData } from "./domain"
import type { EntryEditor } from "./editors"
import type { SavedFilter } from "./saved-filter-store"

import { workspaceHref, workspaceLink } from "./navigation"
import { styles } from "./sidebar.styles"

const navigation = [
  { view: "inbox", name: "Inbox", icon: InboxIcon },
  { view: "today", name: "Today", icon: CalendarDaysIcon },
  { view: "upcoming", name: "Upcoming", icon: CalendarRangeIcon },
  { view: "completed", name: "Completed", icon: CircleCheckIcon },
  { view: "drafts", name: "Drafts", icon: FilePenLineIcon },
  { view: "trash", name: "Trash", icon: Trash2Icon },
] as const

interface SidebarProps {
  data: WorkspaceData
  base: string
  scope: string
  view: View
  today: string
  mobileOpen: boolean
  desktopCollapsed: boolean
  onNavigate: () => void
  onSearch: () => void
  onAdd: () => void
  onEntry: (entry: EntryEditor) => void
  onHide: () => void
  filters: SavedFilter[]
  onAddFilter: () => void
}

export function Sidebar({
  data,
  base,
  scope,
  view,
  today,
  mobileOpen,
  desktopCollapsed,
  onNavigate,
  onSearch,
  onAdd,
  onEntry,
  onHide,
  filters,
  onAddFilter,
}: SidebarProps) {
  const handleKeyDown = useEventCallback(
    (event: KeyboardEvent<HTMLElement>) => {
      if (mobileOpen && event.key === "Escape") {
        event.preventDefault()
        onHide()
      }
    },
  )

  const addTask = useEventCallback(() => onAdd())

  return (
    <>
      {mobileOpen && (
        <Button
          variant="ghost"
          xstyle={styles.scrim}
          aria-label="Close navigation"
          tabIndex={-1}
          onClick={onHide}
        />
      )}
      <Box
        render={<aside />}
        id="workspace-sidebar"
        xstyle={[
          styles.root,
          desktopCollapsed && styles.collapsed,
          mobileOpen && styles.open,
        ]}
        data-mobile-open={mobileOpen}
        onKeyDown={handleKeyDown}
      >
        <ScrollArea aria-label="Sidebar" overscrollContain>
          <Box xstyle={styles.content}>
            <Box xstyle={styles.brand}>
              <img
                {...stylex.props(styles.logo)}
                src="/icons/favicon.svg"
                width={36}
                height={36}
                alt=""
              />
              <strong {...stylex.props(styles.brandName)}>Todo</strong>
              <Box
                xstyle={[styles.mobileClose, mobileOpen && styles.openClose]}
              >
                <Button
                  size="icon"
                  variant="ghost"
                  aria-label="Hide navigation"
                  onClick={onHide}
                  ref={mobileOpen ? focusCloseButton : undefined}
                >
                  <PanelLeftCloseIcon size={18} />
                </Button>
              </Box>
            </Box>
            <Box xstyle={styles.topActions}>
              <Button
                variant="outline"
                xstyle={styles.addTask}
                onClick={addTask}
              >
                <PlusIcon size={18} /> Add task
              </Button>
              <Button variant="ghost" xstyle={styles.search} onClick={onSearch}>
                <SearchIcon size={17} /> Search tasks
              </Button>
            </Box>
            <SidebarNavigation
              data={data}
              base={base}
              scope={scope}
              view={view}
              today={today}
              onNavigate={onNavigate}
              onEntry={onEntry}
              filters={filters}
              onAddFilter={onAddFilter}
            />
          </Box>
        </ScrollArea>
      </Box>
    </>
  )
}

export function SidebarNavigation({
  data,
  base,
  scope,
  view,
  today,
  onNavigate,
  onEntry,
  filters,
  onAddFilter,
}: Pick<
  SidebarProps,
  | "data"
  | "base"
  | "scope"
  | "view"
  | "today"
  | "onNavigate"
  | "onEntry"
  | "filters"
  | "onAddFilter"
>) {
  const browserReady = useBrowserReady()
  const active = data.tasks.filter((task) => !task.completed)

  function viewLink(view: View) {
    return browserReady
      ? workspaceLink(base, scope, view)
      : workspaceHref(base, view)
  }

  const addProject = useEventCallback(() => onEntry({ kind: "project" }))

  const addLabel = useEventCallback(() => onEntry({ kind: "label" }))

  return (
    <Box render={<nav />} aria-label="Workspace">
      <Stack xstyle={styles.items}>
        {navigation.map(({ view: item, name, icon: Icon }) => {
          const count =
            item === "inbox"
              ? active.filter((task) => task.project_id === null).length
              : item === "today"
                ? active.filter(
                    (task) => task.due_date && task.due_date <= today,
                  ).length
                : 0

          return (
            <Button
              variant={item === view ? "secondary" : "ghost"}
              xstyle={styles.item}
              key={item}
              aria-current={item === view ? "page" : undefined}
              render={<Link href={viewLink(item)} preserveState />}
              onClick={onNavigate}
            >
              <Icon size={17} {...stylex.props(styles.itemIcon)} />{" "}
              <Box render={<span />} xstyle={styles.itemName}>
                {name}
              </Box>
              {count > 0 && (
                <small {...stylex.props(styles.count)}>{count}</small>
              )}
            </Button>
          )
        })}
      </Stack>
      <Box xstyle={[styles.items, styles.section]}>
        <Box xstyle={styles.sectionHeader}>
          <Heading render={<h2>My projects</h2>} xstyle={styles.sectionLabel} />
          <Button
            size="icon"
            variant="ghost"
            aria-label="Add project"
            onClick={addProject}
          >
            <PlusIcon size={16} />
          </Button>
        </Box>
        {data.projects.map((project) => (
          <Button
            variant={view === `project:${project.id}` ? "secondary" : "ghost"}
            xstyle={styles.item}
            key={project.id}
            aria-current={view === `project:${project.id}` ? "page" : undefined}
            render={
              <Link href={viewLink(`project:${project.id}`)} preserveState />
            }
            onClick={onNavigate}
          >
            <HashIcon
              size={16}
              {...stylex.props(styles.itemIcon, styles.accent(project.color))}
            />{" "}
            <Box render={<span />} xstyle={styles.itemName}>
              {project.name}
            </Box>
          </Button>
        ))}
        {data.projects.length === 0 && (
          <Button variant="ghost" xstyle={styles.item} onClick={addProject}>
            <PlusIcon size={16} />
            <Box render={<span />} xstyle={styles.itemName}>
              New project
            </Box>
          </Button>
        )}
      </Box>
      <Box xstyle={[styles.items, styles.section]}>
        <Box xstyle={styles.sectionHeader}>
          <Heading render={<h2>Filters</h2>} xstyle={styles.sectionLabel} />
          <Button
            size="icon"
            variant="ghost"
            aria-label="Add filter"
            onClick={onAddFilter}
          >
            <PlusIcon size={16} />
          </Button>
        </Box>
        <Button
          variant={view === "priority" ? "secondary" : "ghost"}
          xstyle={styles.item}
          aria-current={view === "priority" ? "page" : undefined}
          render={<Link href={viewLink("priority")} preserveState />}
          onClick={onNavigate}
        >
          <FlagIcon size={16} />
          <Box render={<span />} xstyle={styles.itemName}>
            Priority 1
          </Box>
        </Button>
        <Button
          variant={view === "undated" ? "secondary" : "ghost"}
          xstyle={styles.item}
          aria-current={view === "undated" ? "page" : undefined}
          render={<Link href={viewLink("undated")} preserveState />}
          onClick={onNavigate}
        >
          <CalendarX2Icon size={16} />
          <Box render={<span />} xstyle={styles.itemName}>
            No date
          </Box>
        </Button>
        {filters.map((filter) => (
          <Button
            key={filter.id}
            variant={view === filter.id ? "secondary" : "ghost"}
            xstyle={styles.item}
            aria-current={view === filter.id ? "page" : undefined}
            render={<Link href={viewLink(filter.id)} preserveState />}
            onClick={onNavigate}
          >
            <FilterIcon size={16} />
            <Box render={<span />} xstyle={styles.itemName}>
              {filter.name}
            </Box>
          </Button>
        ))}
      </Box>
      <Box xstyle={[styles.items, styles.section]}>
        <Box xstyle={styles.sectionHeader}>
          <Heading render={<h2>Labels</h2>} xstyle={styles.sectionLabel} />
          <Button
            size="icon"
            variant="ghost"
            aria-label="Add label"
            onClick={addLabel}
          >
            <PlusIcon size={16} />
          </Button>
        </Box>
        {data.labels.map((label) => (
          <Button
            variant={view === `label:${label.id}` ? "secondary" : "ghost"}
            xstyle={styles.item}
            key={label.id}
            aria-current={view === `label:${label.id}` ? "page" : undefined}
            render={<Link href={viewLink(`label:${label.id}`)} preserveState />}
            onClick={onNavigate}
          >
            <TagIcon
              size={15}
              {...stylex.props(styles.itemIcon, styles.accent(label.color))}
            />
            <Box render={<span />} xstyle={styles.itemName}>
              {label.name}
            </Box>
          </Button>
        ))}
        {data.labels.length === 0 && (
          <Button variant="ghost" xstyle={styles.item} onClick={addLabel}>
            <PlusIcon size={16} />
            <Box render={<span />} xstyle={styles.itemName}>
              New label
            </Box>
          </Button>
        )}
      </Box>
    </Box>
  )
}

function focusCloseButton(node: HTMLElement | null) {
  node?.focus()
}
