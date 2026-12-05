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
                <button className="sidebar-scrim" aria-label="Close navigation" tabIndex={-1} onClick={onHide} />
            )}
            <aside
                className="workspace-sidebar"
                data-mobile-open={mobileOpen}
                onKeyDown={(event) => {
                    if (mobileOpen && event.key === 'Escape') {
                        event.preventDefault();
                        onHide();
                    }
                }}
            >
                <div className="workspace-brand">
                    <div className="brand-icon" aria-hidden>
                        <span />
                        <span />
                        <span />
                    </div>
                    <div>
                        <strong>Daymark</strong>
                        <small>Personal workspace</small>
                    </div>
                    <div className="mobile-close">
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
                <div className="sidebar-top-actions">
                    <Button onClick={onAdd}>
                        <Plus size={18} /> Add task
                    </Button>
                    <button className="search-trigger" onClick={onSearch}>
                        <Search size={17} /> Search tasks
                    </button>
                </div>
                <nav aria-label="Workspace">
                    <div className="nav-items">
                        {navigation.map(({ view: item, name, icon: Icon }) => {
                            const count =
                                item === 'inbox'
                                    ? active.filter((task) => task.project_id === null).length
                                    : item === 'today'
                                      ? active.filter((task) => task.due_date && task.due_date <= today).length
                                      : 0;
                            return (
                                <button
                                    className="nav-item"
                                    key={item}
                                    aria-current={item === view ? 'page' : undefined}
                                    onClick={() => onView(item)}
                                >
                                    <Icon size={17} /> <span>{name}</span>
                                    {count > 0 && <small>{count}</small>}
                                </button>
                            );
                        })}
                    </div>
                    <div className="nav-section">
                        <div className="nav-section-heading">
                            <h2>My projects</h2>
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
                                className="nav-item"
                                key={project.id}
                                aria-current={view === `project:${project.id}` ? 'page' : undefined}
                                onClick={() => onView(`project:${project.id}`)}
                            >
                                <Hash size={16} style={{ color: project.color }} /> <span>{project.name}</span>
                            </button>
                        ))}
                        {data.projects.length === 0 && (
                            <button className="nav-item nav-placeholder" onClick={() => onEntry({ kind: 'project' })}>
                                <Plus size={16} />
                                <span>New project</span>
                            </button>
                        )}
                    </div>
                    <div className="nav-section">
                        <div className="nav-section-heading">
                            <h2>Filters</h2>
                        </div>
                        <button
                            className="nav-item"
                            aria-current={view === 'priority' ? 'page' : undefined}
                            onClick={() => onView('priority')}
                        >
                            <Flag size={16} />
                            <span>Priority 1</span>
                        </button>
                        <button
                            className="nav-item"
                            aria-current={view === 'undated' ? 'page' : undefined}
                            onClick={() => onView('undated')}
                        >
                            <CalendarX2 size={16} />
                            <span>No date</span>
                        </button>
                    </div>
                    <div className="nav-section">
                        <div className="nav-section-heading">
                            <h2>Labels</h2>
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
                                className="nav-item"
                                key={label.id}
                                aria-current={view === `label:${label.id}` ? 'page' : undefined}
                                onClick={() => onView(`label:${label.id}`)}
                            >
                                <Tag size={15} style={{ color: label.color }} />
                                <span>{label.name}</span>
                            </button>
                        ))}
                        {data.labels.length === 0 && (
                            <button className="nav-item nav-placeholder" onClick={() => onEntry({ kind: 'label' })}>
                                <Plus size={16} />
                                <span>New label</span>
                            </button>
                        )}
                    </div>
                </nav>
                <div className="workspace-local">
                    <span /> Local workspace
                </div>
            </aside>
        </>
    );
}
