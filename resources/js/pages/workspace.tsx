import { Head, router } from '@inertiajs/react';
import * as stylex from '@stylexjs/stylex';
import { CalendarDays, CheckCircle2, ChevronRight, Columns3, Ellipsis, Hash, List, Menu, Plus } from 'lucide-react';
import { useRef, useState } from 'react';
import { flushSync } from 'react-dom';

import { ThemeSwitcher } from '@/components/theme-switcher';
import { Badge } from '@/components/ui/badge';
import { Box } from '@/components/ui/box';
import { Button } from '@/components/ui/button';
import { Container } from '@/components/ui/container';
import { Heading } from '@/components/ui/heading';
import { HStack } from '@/components/ui/hstack';
import { Text } from '@/components/ui/text';
import { styles } from '@/workspace/app.styles';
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
} from '@/workspace/domain';
import { NameEditor, SearchDialog, TaskEditor, type EntryEditor } from '@/workspace/editors';
import { Sidebar } from '@/workspace/sidebar';
import { EmptyTasks, CalendarView, TaskGroups, type Group, type TaskContent } from '@/workspace/task-views';

const names: Partial<Record<View, string>> = {
    today: 'Today',
    inbox: 'Inbox',
    upcoming: 'Upcoming',
    completed: 'Completed',
    priority: 'Priority 1',
    undated: 'No date',
};

const subtitles: Partial<Record<View, string>> = {
    inbox: 'A place to capture tasks before you organize them.',
    upcoming: 'See what is scheduled and make time for what comes next.',
    completed: 'Review what you finished or reopen a task.',
    priority: 'Tasks with your highest priority.',
    undated: 'Tasks that do not have a date yet.',
};

const layouts = [
    { value: 'list', name: 'List', icon: List },
    { value: 'board', name: 'Board', icon: Columns3 },
    { value: 'calendar', name: 'Calendar', icon: CalendarDays },
] as const;

const navigationKey = 'todo-workspace-navigation';

interface WorkspaceNavigation {
    view: View;
    layouts: Partial<Record<View, Layout>>;
}

function readNavigation(data: WorkspaceData): WorkspaceNavigation {
    const fallback: WorkspaceNavigation = { view: 'today', layouts: {} };

    try {
        const stored = localStorage.getItem(navigationKey);
        const saved: unknown = stored ? JSON.parse(stored) : null;

        if (!(saved instanceof Object) || !('view' in saved) || !('layouts' in saved)) return fallback;

        const views: View[] = [
            'today',
            'inbox',
            'upcoming',
            'completed',
            'priority',
            'undated',
            ...data.projects.map((project): View => `project:${project.id}`),
            ...data.labels.map((label): View => `label:${label.id}`),
        ];

        const storedLayouts = saved.layouts;

        if (storedLayouts instanceof Object) {
            for (const view of views) {
                const value: unknown = Object.getOwnPropertyDescriptor(storedLayouts, view)?.value;

                if (value === 'list' || value === 'board' || value === 'calendar') {
                    fallback.layouts[view] = value;
                }
            }
        }

        return {
            ...fallback,
            view: views.find((candidate) => candidate === saved.view) ?? 'today',
        };
    } catch {
        return fallback;
    }
}

function taskGroups(data: WorkspaceData, view: View, projectId: number | null, today: string): Group[] {
    const visible = data.tasks.filter((task) => matchesView(task, view, today));

    const tasks = visible.filter(
        (task) => task.parent_id === null || !visible.some((parent) => parent.id === task.parent_id),
    );

    if (projectId !== null) {
        return [
            {
                id: null,
                name: 'No section',
                tasks: tasks.filter((task) => task.section_id === null),
            },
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
            {
                id: null,
                name: 'Overdue',
                tasks: tasks.filter((task) => task.due_date !== today),
            },
            {
                id: null,
                date: today,
                name: 'Due today',
                tasks: tasks.filter((task) => task.due_date === today),
            },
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
        <Box render={<aside />} xstyle={styles.week} aria-label="Week at a glance">
            <Box xstyle={styles.weekHeader}>
                <CalendarDays size={17} />
                <Heading>Week at a glance</Heading>
            </Box>
            <Box xstyle={styles.weekDays}>
                {days.map((date) => {
                    const key = dateKey(date);

                    const hasTasks = data.tasks.some((task) => !task.completed && task.due_date === key);

                    return (
                        <Button
                            type="button"
                            key={key}
                            aria-label={`Open calendar for ${formatDate(date, { dateStyle: 'full' })}${hasTasks ? ', tasks scheduled' : ''}`}
                            variant={key === today ? 'secondary' : 'ghost'}
                            size="sm"
                            xstyle={styles.weekDay}
                            aria-current={key === today ? 'date' : undefined}
                            onClick={() => onDay(key)}
                        >
                            <Box render={<span />}>{formatDate(date, { weekday: 'short' })}</Box>
                            <strong {...stylex.props(styles.weekDate)}>{date.getDate()}</strong>
                            <i {...stylex.props(styles.weekDot, hasTasks && styles.scheduledDot)} />
                        </Button>
                    );
                })}
            </Box>
            <Box xstyle={styles.weekFooter}>
                <Box render={<span />}>
                    {next?.due_date ? `Next task: ${dateLabel(next.due_date, today)}` : 'Nothing scheduled after today'}
                </Box>
                <Button
                    variant="ghost"
                    size="icon"
                    aria-label="Open Upcoming calendar"
                    onClick={() => onDay(next?.due_date ?? today)}
                >
                    <ChevronRight size={17} />
                </Button>
            </Box>
        </Box>
    );
}

export function Workspace(data: WorkspaceData) {
    const today = dateKey(new Date());
    const [navigation, setNavigation] = useState(() => readNavigation(data));
    const { view: currentView, layouts: layoutsByView } = navigation;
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

    const title = project?.name ?? label?.name ?? names[view] ?? 'Today';

    const layout = layoutsByView[view] ?? 'list';
    const groups = taskGroups(data, view, project?.id ?? null, today);
    const done = view === 'completed';
    const count = groups.reduce((total, group) => total + group.tasks.length, 0);
    const empty = count === 0 && !project && view !== 'upcoming';

    const subtitle =
        view === 'today'
            ? formatDate(fromDateKey(today), {
                  weekday: 'long',
                  month: 'long',
                  day: 'numeric',
              })
            : (subtitles[view] ?? (project ? 'Organize your tasks into sections.' : 'Tasks with this label.'));

    function closeNavigation() {
        if (!mobileOpen) return;
        flushSync(() => setMobileOpen(false));
        navigationTrigger.current?.focus();
    }

    function saveNavigation(next: WorkspaceNavigation) {
        setNavigation(next);

        try {
            localStorage.setItem(navigationKey, JSON.stringify(next));
        } catch {
            // Navigation still works if the browser blocks storage.
        }
    }

    function changeView(next: View, layout?: Layout) {
        saveNavigation({
            view: next,
            layouts: layout ? { ...layoutsByView, [next]: layout } : layoutsByView,
        });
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

    function updateTask(task: Task, changes: Partial<Pick<TaskDraft, 'completed' | 'due_date'>>) {
        if (busy) return;
        setMutationError(false);
        router.patch(`/tasks/${task.id}`, changes, {
            preserveScroll: true,
            onStart: () => setBusy(true),
            onError: () => setMutationError(true),
            onFinish: () => setBusy(false),
        });
    }

    function openDay(key: string) {
        setCalendarDate(key);
        changeView('upcoming', 'calendar');
    }

    function editSection(id: number) {
        const section = data.sections.find((item) => item.id === id);

        if (section)
            setEntry({
                kind: 'section',
                id,
                projectId: section.project_id,
                name: section.name,
            });
    }

    const content: TaskContent = {
        tasks: data.tasks,
        projects: data.projects,
        labels: data.labels,
        today,
        onToggle: (task) => updateTask(task, { completed: !task.completed }),
        onEdit: editTask,
        onAdd: addTask,
        busy,
    };

    const calendarTasks = data.tasks.filter((task) =>
        view === 'upcoming' ? !task.completed && task.due_date : matchesView(task, view, today),
    );

    return (
        <Box xstyle={styles.shell}>
            <Head title={`${title} · Todo`} />
            <a
                {...stylex.props(styles.control, styles.skipLink)}
                href="#workspace-content"
                tabIndex={mobileOpen ? -1 : undefined}
            >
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
            <Box render={<main />} xstyle={styles.main} id="workspace-content" inert={mobileOpen}>
                <Box render={<header />} xstyle={styles.bar}>
                    <Box xstyle={styles.location}>
                        <Box render={<span />} xstyle={styles.mobileMenu}>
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
                        </Box>
                        <Box render={<span />} xstyle={styles.locationHint}>
                            Workspace
                        </Box>
                        <ChevronRight size={15} {...stylex.props(styles.locationIcon)} />
                        <strong {...stylex.props(styles.locationName)}>{title}</strong>
                    </Box>
                    <Box xstyle={styles.tools}>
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
                        {(project !== undefined || view === 'upcoming') && (
                            <Box xstyle={styles.layoutSwitch} role="group" aria-label="Layout">
                                {layouts.map(({ value, name, icon: Icon }) =>
                                    !project && value === 'board' ? null : (
                                        <Button
                                            variant={layout === value ? 'outline' : 'ghost'}
                                            size="sm"
                                            key={value}
                                            xstyle={styles.layoutButton}
                                            aria-pressed={layout === value}
                                            onClick={() => changeView(view, value)}
                                        >
                                            <Icon size={16} {...stylex.props(styles.layoutIcon)} />
                                            <Box render={<span />}>{name}</Box>
                                        </Button>
                                    ),
                                )}
                            </Box>
                        )}
                        <ThemeSwitcher />
                    </Box>
                </Box>
                <Container xstyle={styles.content}>
                    <HStack xstyle={styles.headingRow}>
                        <Box>
                            <Heading render={<h1 />} xstyle={styles.title}>
                                {project && (
                                    <Hash
                                        aria-hidden
                                        size={30}
                                        {...stylex.props(styles.titleIcon, styles.accent(project.color))}
                                    />
                                )}
                                {title}
                            </Heading>
                            <Text tone="muted" size="small" xstyle={styles.subtitle}>
                                {subtitle}
                            </Text>
                        </Box>
                        <Box xstyle={styles.actions}>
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
                        </Box>
                    </HStack>
                    {mutationError && (
                        <Text role="alert" xstyle={styles.errors}>
                            Could not update the task. Try again.
                        </Text>
                    )}
                    <Box xstyle={[styles.body, view === 'today' && styles.todayBody]}>
                        <Box>
                            {layout === 'calendar' ? (
                                <CalendarView
                                    date={calendarDate}
                                    onDate={setCalendarDate}
                                    today={today}
                                    tasks={calendarTasks}
                                    onAdd={addTask}
                                    onEdit={editTask}
                                    onReschedule={(task, date) => updateTask(task, { due_date: date })}
                                    busy={busy}
                                />
                            ) : (
                                <>
                                    {!project && view !== 'upcoming' && (
                                        <Box xstyle={styles.summary}>
                                            <Box xstyle={styles.summaryRow}>
                                                <CheckCircle2 size={16} />
                                                <strong {...stylex.props(styles.summaryTitle)}>
                                                    {done ? 'Completed tasks' : 'Tasks'}
                                                </strong>
                                            </Box>
                                            <Badge variant="secondary">{count}</Badge>
                                        </Box>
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
                        </Box>
                        {view === 'today' && <WeekPreview today={today} data={data} onDay={openDay} />}
                    </Box>
                </Container>
            </Box>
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
                    onEditTask={editTask}
                    onAddChild={(parent) =>
                        addTask({
                            parent_id: parent.id,
                            project_id: parent.project_id,
                            section_id: parent.section_id,
                        })
                    }
                />
            )}
            {search && <SearchDialog tasks={data.tasks} onClose={() => setSearch(false)} onEdit={editTask} />}
        </Box>
    );
}
