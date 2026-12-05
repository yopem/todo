import { Head, router } from '@inertiajs/react';
import { CalendarDays, CheckCircle2, ChevronRight, Columns3, Ellipsis, Hash, List, Menu, Plus } from 'lucide-react';
import { useRef, useState } from 'react';
import { Badge } from '../components/ui/badge';
import { Button } from '../components/ui/button';
import {
    addDays,
    dateKey,
    dateLabel,
    formatDate,
    fromDateKey,
    makeDraft,
    matchesView,
    viewId,
    type Layout,
    type Task,
    type TaskDraft,
    type View,
    type WorkspaceData,
} from '../workspace/domain';
import { NameEditor, SearchDialog, TaskEditor, type EntryEditor } from '../workspace/editors';
import { Sidebar } from '../workspace/sidebar';
import { EmptyTasks, CalendarView, TaskGroups, type Group, type TaskContent } from '../workspace/task-views';

const names = {
    today: 'Today',
    inbox: 'Inbox',
    upcoming: 'Upcoming',
    completed: 'Completed',
    priority: 'Priority 1',
    undated: 'No date',
};
const layouts = [
    { value: 'list', name: 'List', icon: List },
    { value: 'board', name: 'Board', icon: Columns3 },
    { value: 'calendar', name: 'Calendar', icon: CalendarDays },
] as const;

function taskGroups(data: WorkspaceData, view: View, projectId: number | null, today: string): Group[] {
    const visible = data.tasks.filter((task) => matchesView(task, view, today));
    const tasks = visible.filter(
        (task) => task.parent_id === null || !visible.some((parent) => parent.id === task.parent_id),
    );
    if (projectId !== null) {
        return [
            { id: null, name: 'No section', tasks: tasks.filter((task) => task.section_id === null) },
            ...data.sections
                .filter((section) => section.project_id === projectId)
                .map((section) => ({
                    id: section.id,
                    name: section.name,
                    tasks: tasks.filter((task) => task.section_id === section.id),
                })),
        ];
    }
    if (view === 'upcoming') {
        const dates = [...new Set([today, ...tasks.flatMap((task) => (task.due_date ? [task.due_date] : []))])].sort();
        return dates.map((date) => ({
            id: null,
            date,
            name: dateLabel(date, today),
            tasks: tasks.filter((task) => task.due_date === date),
        }));
    }
    if (view === 'today' && tasks.some((task) => task.due_date && task.due_date < today)) {
        return [
            { id: null, name: 'Overdue', tasks: tasks.filter((task) => task.due_date !== today) },
            { id: null, date: today, name: 'Due today', tasks: tasks.filter((task) => task.due_date === today) },
        ];
    }
    return [{ id: null, name: '', tasks }];
}

function WeekPreview({ today, data, onDay }: { today: string; data: WorkspaceData; onDay: (key: string) => void }) {
    const first = fromDateKey(today);
    const days = Array.from({ length: 7 }, (_, index) => addDays(first, index));
    const next = data.tasks
        .filter((task) => !task.completed && task.due_date && task.due_date > today)
        .sort((a, b) => (a.due_date ?? '').localeCompare(b.due_date ?? ''))[0];
    return (
        <aside className="week-preview" aria-label="Week at a glance">
            <div className="week-header">
                <CalendarDays size={17} />
                <h2>Week at a glance</h2>
            </div>
            <div className="week-days">
                {days.map((date) => {
                    const key = dateKey(date);
                    const hasTasks = data.tasks.some((task) => !task.completed && task.due_date === key);
                    return (
                        <button
                            type="button"
                            key={key}
                            aria-label={`Open calendar for ${formatDate(date, { dateStyle: 'full' })}${hasTasks ? ', tasks scheduled' : ''}`}
                            aria-current={key === today ? 'date' : undefined}
                            onClick={() => onDay(key)}
                        >
                            <span>{formatDate(date, { weekday: 'short' })}</span>
                            <strong>{date.getDate()}</strong>
                            <i data-scheduled={hasTasks} />
                        </button>
                    );
                })}
            </div>
            <div className="week-footer">
                <span>
                    {next?.due_date ? `Next task: ${dateLabel(next.due_date, today)}` : 'Nothing scheduled after today'}
                </span>
                <Button
                    variant="ghost"
                    size="icon"
                    aria-label="Open Upcoming calendar"
                    onClick={() => onDay(next?.due_date ?? today)}
                >
                    <ChevronRight size={17} />
                </Button>
            </div>
        </aside>
    );
}

export function Workspace(data: WorkspaceData) {
    const today = dateKey(new Date());
    const [currentView, setView] = useState<View>('today');
    const [layoutsByView, setLayouts] = useState<Partial<Record<View, Layout>>>({});
    const [calendarDate, setCalendarDate] = useState(today);
    const [mobileOpen, setMobileOpen] = useState(false);
    const navigationTrigger = useRef<HTMLButtonElement>(null);
    const [entry, setEntry] = useState<EntryEditor>();
    const [editor, setEditor] = useState<{ draft: TaskDraft; task?: Task }>();
    const [search, setSearch] = useState(false);
    const [busy, setBusy] = useState(false);
    const [mutationError, setMutationError] = useState(false);
    const project = data.projects.find((item) => item.id === viewId(currentView, 'project'));
    const label = data.labels.find((item) => item.id === viewId(currentView, 'label'));
    const view =
        (!project && currentView.startsWith('project:')) || (!label && currentView.startsWith('label:'))
            ? 'today'
            : currentView;
    const title = project?.name ?? label?.name ?? (view in names ? names[view as keyof typeof names] : 'Today');
    const layout = layoutsByView[view] ?? 'list';
    const groups = taskGroups(data, view, project?.id ?? null, today);
    const done = view === 'completed';
    const count = groups.reduce((total, group) => total + group.tasks.length, 0);
    const empty = count === 0 && !project && view !== 'upcoming';
    const subtitle =
        view === 'today'
            ? formatDate(fromDateKey(today), { weekday: 'long', month: 'long', day: 'numeric' })
            : ({
                  inbox: 'A place to capture tasks before you organize them.',
                  upcoming: 'See what is scheduled and make time for what comes next.',
                  completed: 'Review what you finished or reopen a task.',
                  priority: 'Tasks with your highest priority.',
                  undated: 'Tasks that do not have a date yet.',
              }[view as string] ?? (project ? 'Organize your tasks into sections.' : 'Tasks with this label.'));

    function closeNavigation() {
        setMobileOpen(false);
        if (mobileOpen) requestAnimationFrame(() => navigationTrigger.current?.focus());
    }

    function changeView(next: View) {
        setView(next);
        closeNavigation();
        setMutationError(false);
    }

    function addTask(change?: Partial<TaskDraft>) {
        setMobileOpen(false);
        setEditor({ draft: makeDraft(done ? 'inbox' : view, today, change) });
    }

    function editTask(task: Task) {
        setSearch(false);
        const { id: _id, ...draft } = task;
        setEditor({ task, draft });
    }

    function toggleTask(task: Task) {
        setMutationError(false);
        router.patch(
            `/tasks/${task.id}`,
            { completed: !task.completed },
            {
                preserveScroll: true,
                onStart: () => setBusy(true),
                onError: () => setMutationError(true),
                onFinish: () => setBusy(false),
            },
        );
    }

    function openDay(key: string) {
        setCalendarDate(key);
        setLayouts((previous) => ({ ...previous, upcoming: 'calendar' }));
        changeView('upcoming');
    }

    function editSection(id: number) {
        const section = data.sections.find((item) => item.id === id);
        if (section) setEntry({ kind: 'section', id, projectId: section.project_id, name: section.name });
    }

    const content: TaskContent = {
        tasks: data.tasks,
        projects: data.projects,
        labels: data.labels,
        today,
        onToggle: toggleTask,
        onEdit: editTask,
        onAdd: addTask,
        busy,
    };
    const calendarTasks = data.tasks.filter((task) =>
        view === 'upcoming' ? !task.completed && task.due_date : matchesView(task, view, today),
    );
    return (
        <div className="daymark">
            <Head title={`${title} · Daymark`} />
            <a className="skip-link" href="#workspace-content" tabIndex={mobileOpen ? -1 : undefined}>
                Skip to tasks
            </a>
            <Sidebar
                data={data}
                view={view}
                today={today}
                mobileOpen={mobileOpen}
                onHide={closeNavigation}
                onView={changeView}
                onSearch={() => {
                    setSearch(true);
                    setMobileOpen(false);
                }}
                onAdd={addTask}
                onEntry={(item) => {
                    setEntry(item);
                    setMobileOpen(false);
                }}
            />
            <main className="workspace-main" id="workspace-content" inert={mobileOpen}>
                <header className="workspace-bar">
                    <div className="workspace-location">
                        <span className="mobile-menu">
                            <Button
                                size="icon"
                                variant="ghost"
                                ref={navigationTrigger}
                                aria-label="Open navigation"
                                aria-expanded={mobileOpen}
                                onClick={() => setMobileOpen(true)}
                            >
                                <Menu size={19} />
                            </Button>
                        </span>
                        <span>Workspace</span>
                        <ChevronRight size={15} />
                        <strong>{title}</strong>
                    </div>
                    <div className="workspace-tools">
                        {project && (
                            <Button
                                variant="ghost"
                                size="icon"
                                aria-label="Edit project"
                                onClick={() => setEntry({ kind: 'project', ...project })}
                            >
                                <Ellipsis size={19} />
                            </Button>
                        )}
                        {label && (
                            <Button
                                variant="ghost"
                                size="icon"
                                aria-label="Edit label"
                                onClick={() => setEntry({ kind: 'label', ...label })}
                            >
                                <Ellipsis size={19} />
                            </Button>
                        )}
                        {(project || view === 'upcoming') && (
                            <div className="layout-switch" role="group" aria-label="Layout">
                                {layouts
                                    .filter((item) => project || item.value !== 'board')
                                    .map(({ value, name, icon: Icon }) => (
                                        <Button
                                            variant={layout === value ? 'outline' : 'ghost'}
                                            size="sm"
                                            key={value}
                                            aria-pressed={layout === value}
                                            onClick={() => setLayouts((previous) => ({ ...previous, [view]: value }))}
                                        >
                                            <Icon size={16} />
                                            <span>{name}</span>
                                        </Button>
                                    ))}
                            </div>
                        )}
                    </div>
                </header>
                <div className={`workspace-content${layout === 'list' && view === 'today' ? ' workspace-today' : ''}`}>
                    <div className="view-heading">
                        <div>
                            <h1>
                                {project && <Hash aria-hidden size={30} style={{ color: project.color }} />}
                                {title}
                            </h1>
                            <p>{subtitle}</p>
                        </div>
                        <div className="heading-actions">
                            {project && (
                                <Button
                                    variant="outline"
                                    onClick={() => setEntry({ kind: 'section', projectId: project.id })}
                                >
                                    <Plus size={16} /> Section
                                </Button>
                            )}
                            {!done && (
                                <Button onClick={() => addTask()}>
                                    <Plus size={16} /> Add task
                                </Button>
                            )}
                        </div>
                    </div>
                    {mutationError && (
                        <p role="alert" className="form-errors">
                            Could not update the task. Try again.
                        </p>
                    )}
                    <div className="view-body">
                        <div className="view-tasks">
                            {layout === 'calendar' ? (
                                <CalendarView
                                    date={calendarDate}
                                    onDate={setCalendarDate}
                                    today={today}
                                    tasks={calendarTasks}
                                    onAdd={addTask}
                                    onEdit={editTask}
                                />
                            ) : (
                                <>
                                    {!project && view !== 'upcoming' && (
                                        <div className="view-summary">
                                            <div>
                                                <CheckCircle2 size={16} />
                                                <strong>{done ? 'Completed tasks' : 'Tasks'}</strong>
                                            </div>
                                            <Badge variant="secondary">{count}</Badge>
                                        </div>
                                    )}
                                    {empty ? (
                                        <EmptyTasks
                                            kind={view === 'today' || view === 'inbox' || done ? view : 'other'}
                                            onAdd={done ? undefined : () => addTask()}
                                        />
                                    ) : (
                                        <TaskGroups
                                            groups={groups}
                                            content={content}
                                            board={layout === 'board'}
                                            showAdd={!done}
                                            onEditSection={project ? editSection : undefined}
                                        />
                                    )}
                                </>
                            )}
                        </div>
                        {view === 'today' && <WeekPreview today={today} data={data} onDay={openDay} />}
                    </div>
                </div>
            </main>
            {entry && (
                <NameEditor
                    key={`${entry.kind}:${entry.id ?? 'new'}`}
                    entry={entry}
                    onClose={() => setEntry(undefined)}
                />
            )}
            {editor && (
                <TaskEditor
                    key={`${editor.task?.id ?? 'new'}:${editor.draft.parent_id ?? ''}`}
                    task={editor.task}
                    draft={editor.draft}
                    data={data}
                    onClose={() => setEditor(undefined)}
                    onEditChild={editTask}
                    onAddChild={(parent) =>
                        addTask({ parent_id: parent.id, project_id: parent.project_id, section_id: parent.section_id })
                    }
                />
            )}
            {search && <SearchDialog tasks={data.tasks} onClose={() => setSearch(false)} onEdit={editTask} />}
        </div>
    );
}
