import * as stylex from '@stylexjs/stylex';
import { Heading } from '../components/ui/heading';
import { Stack } from '../components/ui/stack';
import { styles } from './sidebar.styles';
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
import { Button } from '../components/ui/button';
import type { View, WorkspaceData } from './domain';
import type { EntryEditor } from './editors';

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
                <button
                    {...stylex.props(styles.control, styles.scrim)}
                    aria-label="Close navigation"
                    tabIndex={-1}
                    onClick={onHide}
                />
            )}
            <aside
                {...stylex.props(styles.root, mobileOpen && styles.open)}
                data-mobile-open={mobileOpen}
                onKeyDown={(event) => {
                    if (mobileOpen && event.key === 'Escape') {
                        event.preventDefault();
                        onHide();
                    }
                }}
            >
                <div {...stylex.props(styles.brand)}>
                    <div {...stylex.props(styles.logo)} aria-hidden>
                        <span {...stylex.props(styles.logoStroke)} />
                        <span {...stylex.props(styles.logoStroke, styles.logoMiddle)} />
                        <span {...stylex.props(styles.logoStroke, styles.logoBottom)} />
                    </div>
                    <div>
                        <strong {...stylex.props(styles.brandName)}>Daymark</strong>
                        <small {...stylex.props(styles.brandSubtitle)}>Personal workspace</small>
                    </div>
                    <div {...stylex.props(styles.mobileClose, mobileOpen && styles.openClose)}>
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
                    </div>
                </div>
                <div {...stylex.props(styles.topActions)}>
                    <Button xstyle={styles.addTask} onClick={onAdd}>
                        <Plus size={18} /> Add task
                    </Button>
                    <button {...stylex.props(styles.control, styles.search)} onClick={onSearch}>
                        <Search size={17} /> Search tasks
                    </button>
                </div>
                <nav aria-label="Workspace">
                    <Stack xstyle={styles.items}>
                        {navigation.map(({ view: item, name, icon: Icon }) => {
                            const count =
                                item === 'inbox'
                                    ? active.filter((task) => task.project_id === null).length
                                    : item === 'today'
                                      ? active.filter((task) => task.due_date && task.due_date <= today).length
                                      : 0;
                            return (
                                <button
                                    {...stylex.props(styles.control, styles.item, item === view && styles.active)}
                                    key={item}
                                    aria-current={item === view ? 'page' : undefined}
                                    onClick={() => onView(item)}
                                >
                                    <Icon size={17} {...stylex.props(styles.itemIcon)} />{' '}
                                    <span {...stylex.props(styles.itemName)}>{name}</span>
                                    {count > 0 && <small {...stylex.props(styles.count)}>{count}</small>}
                                </button>
                            );
                        })}
                    </Stack>
                    <div {...stylex.props(styles.items, styles.section)}>
                        <div {...stylex.props(styles.sectionHeader)}>
                            <Heading xstyle={styles.sectionHeading}>My projects</Heading>
                            <Button
                                size="icon"
                                variant="ghost"
                                aria-label="Add project"
                                onClick={() => onEntry({ kind: 'project' })}
                            >
                                <Plus size={16} />
                            </Button>
                        </div>
                        {data.projects.map((project) => (
                            <button
                                {...stylex.props(
                                    styles.control,
                                    styles.item,
                                    view === `project:${project.id}` && styles.active,
                                )}
                                key={project.id}
                                aria-current={view === `project:${project.id}` ? 'page' : undefined}
                                onClick={() => onView(`project:${project.id}`)}
                            >
                                <Hash size={16} {...stylex.props(styles.itemIcon, styles.accent(project.color))} />{' '}
                                <span {...stylex.props(styles.itemName)}>{project.name}</span>
                            </button>
                        ))}
                        {data.projects.length === 0 && (
                            <button
                                {...stylex.props(styles.control, styles.item, styles.placeholder)}
                                onClick={() => onEntry({ kind: 'project' })}
                            >
                                <Plus size={16} />
                                <span {...stylex.props(styles.itemName)}>New project</span>
                            </button>
                        )}
                    </div>
                    <div {...stylex.props(styles.items, styles.section)}>
                        <div {...stylex.props(styles.sectionHeader)}>
                            <Heading xstyle={styles.sectionHeading}>Filters</Heading>
                        </div>
                        <button
                            {...stylex.props(styles.control, styles.item, view === 'priority' && styles.active)}
                            aria-current={view === 'priority' ? 'page' : undefined}
                            onClick={() => onView('priority')}
                        >
                            <Flag size={16} />
                            <span {...stylex.props(styles.itemName)}>Priority 1</span>
                        </button>
                        <button
                            {...stylex.props(styles.control, styles.item, view === 'undated' && styles.active)}
                            aria-current={view === 'undated' ? 'page' : undefined}
                            onClick={() => onView('undated')}
                        >
                            <CalendarX2 size={16} />
                            <span {...stylex.props(styles.itemName)}>No date</span>
                        </button>
                    </div>
                    <div {...stylex.props(styles.items, styles.section)}>
                        <div {...stylex.props(styles.sectionHeader)}>
                            <Heading xstyle={styles.sectionHeading}>Labels</Heading>
                            <Button
                                size="icon"
                                variant="ghost"
                                aria-label="Add label"
                                onClick={() => onEntry({ kind: 'label' })}
                            >
                                <Plus size={16} />
                            </Button>
                        </div>
                        {data.labels.map((label) => (
                            <button
                                {...stylex.props(
                                    styles.control,
                                    styles.item,
                                    view === `label:${label.id}` && styles.active,
                                )}
                                key={label.id}
                                aria-current={view === `label:${label.id}` ? 'page' : undefined}
                                onClick={() => onView(`label:${label.id}`)}
                            >
                                <Tag size={15} {...stylex.props(styles.itemIcon, styles.accent(label.color))} />
                                <span {...stylex.props(styles.itemName)}>{label.name}</span>
                            </button>
                        ))}
                        {data.labels.length === 0 && (
                            <button
                                {...stylex.props(styles.control, styles.item, styles.placeholder)}
                                onClick={() => onEntry({ kind: 'label' })}
                            >
                                <Plus size={16} />
                                <span {...stylex.props(styles.itemName)}>New label</span>
                            </button>
                        )}
                    </div>
                </nav>
                <div {...stylex.props(styles.local)}>
                    <span {...stylex.props(styles.online)} /> Local workspace
                </div>
            </aside>
        </>
    );
}
