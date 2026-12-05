import * as stylex from '@stylexjs/stylex';
import {
    CalendarDays,
    CalendarRange,
    CircleCheck,
    Flag,
    Hash,
    Inbox,
    PanelLeftClose,
    Plus,
    Search,
    Tag,
    CalendarX2,
} from 'lucide-react';

import { Box } from '@/components/ui/box';
import { Button } from '@/components/ui/button';
import { Stack } from '@/components/ui/stack';
import { Text } from '@/components/ui/text';

import type { View, WorkspaceData } from './domain';
import type { EntryEditor } from './editors';

import { styles } from './sidebar.styles';

const navigation = [
    { view: 'inbox', name: 'Inbox', icon: Inbox },
    { view: 'today', name: 'Today', icon: CalendarDays },
    { view: 'upcoming', name: 'Upcoming', icon: CalendarRange },
    { view: 'completed', name: 'Completed', icon: CircleCheck },
] as const;

export function Sidebar({
    data,
    view,
    today,
    mobileOpen,
    onView,
    onSearch,
    onAdd,
    onEntry,
    onHide,
}: {
    data: WorkspaceData;
    view: View;
    today: string;
    mobileOpen: boolean;
    onView: (view: View) => void;
    onSearch: () => void;
    onAdd: () => void;
    onEntry: (entry: EntryEditor) => void;
    onHide: () => void;
}) {
    const active = data.tasks.filter((task) => !task.completed);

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
                xstyle={[styles.root, mobileOpen && styles.open]}
                data-mobile-open={mobileOpen}
                onKeyDown={(event) => {
                    if (mobileOpen && event.key === 'Escape') {
                        event.preventDefault();
                        onHide();
                    }
                }}
            >
                <Box xstyle={styles.brand}>
                    <img {...stylex.props(styles.logo)} src="/icons/favicon.svg" width={36} height={36} alt="" />
                    <strong {...stylex.props(styles.brandName)}>Todo</strong>
                    <Box xstyle={[styles.mobileClose, mobileOpen && styles.openClose]}>
                        <Button
                            size="icon"
                            variant="ghost"
                            aria-label="Hide navigation"
                            onClick={onHide}
                            ref={
                                mobileOpen
                                    ? (node) => {
                                          node?.focus();
                                      }
                                    : undefined
                            }
                        >
                            <PanelLeftClose size={18} />
                        </Button>
                    </Box>
                </Box>
                <Box xstyle={styles.topActions}>
                    <Button xstyle={styles.addTask} onClick={onAdd}>
                        <Plus size={18} /> Add task
                    </Button>
                    <Button variant="outline" xstyle={styles.search} onClick={onSearch}>
                        <Search size={17} /> Search tasks
                    </Button>
                </Box>
                <Box render={<nav />} aria-label="Workspace">
                    <Stack xstyle={styles.items}>
                        {navigation.map(({ view: item, name, icon: Icon }) => {
                            const count =
                                item === 'inbox'
                                    ? active.filter((task) => task.project_id === null).length
                                    : item === 'today'
                                      ? active.filter((task) => task.due_date && task.due_date <= today).length
                                      : 0;

                            return (
                                <Button
                                    variant={item === view ? 'secondary' : 'ghost'}
                                    xstyle={styles.item}
                                    key={item}
                                    aria-current={item === view ? 'page' : undefined}
                                    onClick={() => onView(item)}
                                >
                                    <Icon size={17} {...stylex.props(styles.itemIcon)} />{' '}
                                    <Box render={<span />} xstyle={styles.itemName}>
                                        {name}
                                    </Box>
                                    {count > 0 && <small {...stylex.props(styles.count)}>{count}</small>}
                                </Button>
                            );
                        })}
                    </Stack>
                    <Box xstyle={[styles.items, styles.section]}>
                        <Box xstyle={styles.sectionHeader}>
                            <Text role="heading" aria-level={2} size="small" tone="muted" variant="label">
                                My projects
                            </Text>
                            <Button
                                size="icon"
                                variant="ghost"
                                aria-label="Add project"
                                onClick={() => onEntry({ kind: 'project' })}
                            >
                                <Plus size={16} />
                            </Button>
                        </Box>
                        {data.projects.map((project) => (
                            <Button
                                variant={view === `project:${project.id}` ? 'secondary' : 'ghost'}
                                xstyle={styles.item}
                                key={project.id}
                                aria-current={view === `project:${project.id}` ? 'page' : undefined}
                                onClick={() => onView(`project:${project.id}`)}
                            >
                                <Hash size={16} {...stylex.props(styles.itemIcon, styles.accent(project.color))} />{' '}
                                <Box render={<span />} xstyle={styles.itemName}>
                                    {project.name}
                                </Box>
                            </Button>
                        ))}
                        {data.projects.length === 0 && (
                            <Button variant="ghost" xstyle={styles.item} onClick={() => onEntry({ kind: 'project' })}>
                                <Plus size={16} />
                                <Box render={<span />} xstyle={styles.itemName}>
                                    New project
                                </Box>
                            </Button>
                        )}
                    </Box>
                    <Box xstyle={[styles.items, styles.section]}>
                        <Box xstyle={styles.sectionHeader}>
                            <Text role="heading" aria-level={2} size="small" tone="muted" variant="label">
                                Filters
                            </Text>
                        </Box>
                        <Button
                            variant={view === 'priority' ? 'secondary' : 'ghost'}
                            xstyle={styles.item}
                            aria-current={view === 'priority' ? 'page' : undefined}
                            onClick={() => onView('priority')}
                        >
                            <Flag size={16} />
                            <Box render={<span />} xstyle={styles.itemName}>
                                Priority 1
                            </Box>
                        </Button>
                        <Button
                            variant={view === 'undated' ? 'secondary' : 'ghost'}
                            xstyle={styles.item}
                            aria-current={view === 'undated' ? 'page' : undefined}
                            onClick={() => onView('undated')}
                        >
                            <CalendarX2 size={16} />
                            <Box render={<span />} xstyle={styles.itemName}>
                                No date
                            </Box>
                        </Button>
                    </Box>
                    <Box xstyle={[styles.items, styles.section]}>
                        <Box xstyle={styles.sectionHeader}>
                            <Text role="heading" aria-level={2} size="small" tone="muted" variant="label">
                                Labels
                            </Text>
                            <Button
                                size="icon"
                                variant="ghost"
                                aria-label="Add label"
                                onClick={() => onEntry({ kind: 'label' })}
                            >
                                <Plus size={16} />
                            </Button>
                        </Box>
                        {data.labels.map((label) => (
                            <Button
                                variant={view === `label:${label.id}` ? 'secondary' : 'ghost'}
                                xstyle={styles.item}
                                key={label.id}
                                aria-current={view === `label:${label.id}` ? 'page' : undefined}
                                onClick={() => onView(`label:${label.id}`)}
                            >
                                <Tag size={15} {...stylex.props(styles.itemIcon, styles.accent(label.color))} />
                                <Box render={<span />} xstyle={styles.itemName}>
                                    {label.name}
                                </Box>
                            </Button>
                        ))}
                        {data.labels.length === 0 && (
                            <Button variant="ghost" xstyle={styles.item} onClick={() => onEntry({ kind: 'label' })}>
                                <Plus size={16} />
                                <Box render={<span />} xstyle={styles.itemName}>
                                    New label
                                </Box>
                            </Button>
                        )}
                    </Box>
                </Box>
            </Box>
        </>
    );
}
