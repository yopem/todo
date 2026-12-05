import * as stylex from '@stylexjs/stylex';
import { Box } from '../components/ui/box';
import { Heading } from '../components/ui/heading';
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia } from '../components/ui/empty';
import { styles } from './views.styles';
import { CalendarDays, Check, ChevronLeft, ChevronRight, ListTodo, Plus, Tag } from 'lucide-react';
import { useRef, useState } from 'react';
import { Button } from '../components/ui/button';
import { Calendar } from '../components/ui/calendar';
import { Popover, PopoverPopup, PopoverTitle, PopoverTrigger } from '../components/ui/popover';
import {
    addDays,
    dateKey,
    dateLabel,
    formatDate,
    fromDateKey,
    type Label,
    type Project,
    type Task,
    type TaskDraft,
} from './domain';

export type Group = { id: number | null; name: string; tasks: Task[]; date?: string };
export type TaskActions = {
    onEdit: (task: Task) => void;
    onToggle: (task: Task) => void;
    onAdd: (draft?: Partial<TaskDraft>) => void;
};
export type TaskContent = TaskActions & {
    tasks: Task[];
    today: string;
    projects: Project[];
    labels: Label[];
    busy: boolean;
};

function priorityStyle(priority: number) {
    if (priority === 1) return styles.priority1;
    if (priority === 2) return styles.priority2;
    if (priority === 3) return styles.priority3;
    return styles.normalPriority;
}

export function TaskRow({
    task,
    childrenCount,
    board,
    today,
    projects,
    labels,
    busy,
    onToggle,
    onEdit,
}: Omit<TaskContent, 'tasks' | 'onAdd'> & { task: Task; childrenCount: number; board: boolean }) {
    const project = projects.find((candidate) => candidate.id === task.project_id);
    return (
        <div {...stylex.props(styles.row, board && styles.boardRow)}>
            <Button
                variant="outline"
                size="icon-xs"
                xstyle={[styles.check, priorityStyle(task.priority)]}
                data-priority={task.priority}
                aria-label={`${task.completed ? 'Reopen' : 'Complete'} ${task.title}`}
                disabled={busy}
                onClick={() => onToggle(task)}
            >
                <Check
                    size={13}
                    aria-hidden
                    {...stylex.props(styles.checkIcon, task.completed && styles.checkIconVisible)}
                />
            </Button>
            <Button variant="ghost" xstyle={styles.taskButton} onClick={() => onEdit(task)}>
                <span {...stylex.props(styles.taskTitle, task.completed && styles.complete)}>{task.title}</span>
                {task.description && <span {...stylex.props(styles.description)}>{task.description}</span>}
                <span {...stylex.props(styles.meta)}>
                    {task.due_date && (
                        <span
                            {...stylex.props(
                                styles.metaItem,
                                !task.completed && task.due_date < today && styles.overdue,
                            )}
                        >
                            <CalendarDays size={13} /> {dateLabel(task.due_date, today)}
                            {task.due_time && `, ${task.due_time.slice(0, 5)}`}
                        </span>
                    )}
                    {labels
                        .filter((label) => task.labels.includes(label.id))
                        .map((label) => (
                            <span key={label.id} {...stylex.props(styles.metaItem)}>
                                <Tag size={12} {...stylex.props(styles.accent(label.color))} /> {label.name}
                            </span>
                        ))}
                    {project && (
                        <span {...stylex.props(styles.metaItem)}>
                            <i {...stylex.props(styles.projectDot, styles.projectColor(project.color))} />{' '}
                            {project.name}
                        </span>
                    )}
                    {childrenCount > 0 && (
                        <span {...stylex.props(styles.metaItem)}>
                            {childrenCount} {childrenCount === 1 ? 'subtask' : 'subtasks'}
                        </span>
                    )}
                </span>
            </Button>
        </div>
    );
}

export function TaskGroups({
    groups,
    content,
    board,
    onEditSection,
    showAdd,
}: {
    groups: Group[];
    content: TaskContent;
    board: boolean;
    showAdd: boolean;
    onEditSection?: (id: number) => void;
}) {
    return (
        <div {...stylex.props(board ? styles.board : styles.groups)} data-layout={board ? 'board' : 'list'}>
            {groups.map((group) => {
                const sectionId = group.id;
                return (
                    <Box
                        render={<section />}
                        xstyle={[styles.group, board && styles.boardGroup]}
                        key={group.date ?? group.id ?? 'main'}
                    >
                        {group.name && (
                            <div {...stylex.props(styles.groupHeader)}>
                                <Heading>
                                    {group.name} <span {...stylex.props(styles.groupCount)}>{group.tasks.length}</span>
                                </Heading>
                                {sectionId !== null && onEditSection && (
                                    <Button
                                        type="button"
                                        variant="ghost"
                                        size="sm"
                                        aria-label={`Edit ${group.name} section`}
                                        onClick={() => onEditSection(sectionId)}
                                    >
                                        ···
                                    </Button>
                                )}
                            </div>
                        )}
                        {group.tasks.map((task) => (
                            <TaskRow
                                key={task.id}
                                {...content}
                                task={task}
                                board={board}
                                childrenCount={content.tasks.filter((child) => child.parent_id === task.id).length}
                            />
                        ))}
                        {showAdd && group.name !== 'Overdue' && (
                            <Button
                                variant="ghost"
                                size="sm"
                                xstyle={styles.add}
                                onClick={() =>
                                    content.onAdd({
                                        section_id: group.id,
                                        ...(group.date ? { due_date: group.date } : {}),
                                    })
                                }
                            >
                                <Plus size={16} /> Add task
                            </Button>
                        )}
                    </Box>
                );
            })}
        </div>
    );
}

export function EmptyTasks({ kind, onAdd }: { kind: 'today' | 'inbox' | 'completed' | 'other'; onAdd?: () => void }) {
    const words = {
        today: ['Your day is clear', 'Add something you want to get done today, or plan ahead in Upcoming.'],
        inbox: ['Your inbox is empty', 'Capture a task here now. You can decide where it belongs later.'],
        completed: ['No completed tasks yet', 'Tasks show up here when you mark them complete.'],
        other: ['No tasks here yet', 'Add a task to get started.'],
    };
    const [title, description] = words[kind];
    return (
        <Empty>
            <EmptyHeader>
                <EmptyMedia variant="icon" aria-hidden>
                    <ListTodo size={18} />
                </EmptyMedia>
                <Heading>{title}</Heading>
                <EmptyDescription>{description}</EmptyDescription>
            </EmptyHeader>
            {onAdd && (
                <EmptyContent>
                    <Button variant="outline" onClick={onAdd}>
                        <Plus size={16} /> Add a task
                    </Button>
                </EmptyContent>
            )}
        </Empty>
    );
}

const calendarPeriods = [
    { key: 'month', label: 'Month', region: 'Monthly calendar' },
    { key: 'week', label: 'Week', region: 'Weekly calendar' },
    { key: '3 days', label: '3 days', region: '3-day calendar' },
] as const;

type CalendarPeriod = (typeof calendarPeriods)[number]['key'];

export function CalendarView({
    date,
    onDate,
    today,
    tasks,
    onAdd,
    onEdit,
    onReschedule,
    busy,
}: {
    date: string;
    onDate: (value: string) => void;
    today: string;
    tasks: Task[];
    onAdd: TaskActions['onAdd'];
    onEdit: TaskActions['onEdit'];
    onReschedule: (task: Task, date: string) => void;
    busy: boolean;
}) {
    const draggedTask = useRef<Task | null>(null);
    const [dropDay, setDropDay] = useState<string>();
    const [period, setPeriod] = useState<CalendarPeriod>(() =>
        typeof window !== 'undefined' && window.matchMedia('(max-width: 720px)').matches ? '3 days' : 'month',
    );
    const [datePickerOpen, setDatePickerOpen] = useState(false);
    const month = period === 'month';
    const threeDays = period === '3 days';
    const columns = threeDays ? 3 : 7;
    const anchor = fromDateKey(date);
    const first = month ? new Date(anchor.getFullYear(), anchor.getMonth(), 1) : anchor;
    const offset = (first.getDay() + 6) % 7;
    const start = threeDays ? anchor : addDays(first, -offset);
    const days = Array.from({ length: month ? 42 : columns }, (_, index) => addDays(start, index));
    const title = month
        ? formatDate(first, { month: 'long', year: 'numeric' })
        : new Intl.DateTimeFormat(undefined, {
              month: 'short',
              day: 'numeric',
              year: 'numeric',
          }).formatRange(start, addDays(start, columns - 1));
    function step(delta: number) {
        const next = month
            ? new Date(first.getFullYear(), first.getMonth() + delta, 1)
            : addDays(anchor, delta * columns);
        onDate(dateKey(next));
    }
    return (
        <section aria-label={calendarPeriods.find(({ key }) => key === period)?.region}>
            <div {...stylex.props(styles.calendarBar)}>
                <Heading aria-live="polite">{title}</Heading>
                <div {...stylex.props(styles.calendarNav)}>
                    <div {...stylex.props(styles.periodSwitch)} role="group" aria-label="Calendar period">
                        {calendarPeriods.map(({ key, label }) => (
                            <Button
                                key={key}
                                variant={key === period ? 'outline' : 'ghost'}
                                size="sm"
                                xstyle={styles.periodButton}
                                aria-pressed={key === period}
                                onClick={() => setPeriod(key)}
                            >
                                {label}
                            </Button>
                        ))}
                    </div>
                    <div {...stylex.props(styles.calendarNav)}>
                        <Popover open={datePickerOpen} onOpenChange={setDatePickerOpen}>
                            <PopoverTrigger render={<Button variant="ghost" size="icon" />} aria-label="Jump to date">
                                <CalendarDays size={17} />
                            </PopoverTrigger>
                            <PopoverPopup align="end">
                                <PopoverTitle>Jump to date</PopoverTitle>
                                <Calendar
                                    mode="single"
                                    required
                                    weekStartsOn={1}
                                    defaultMonth={anchor}
                                    selected={anchor}
                                    onSelect={(day) => {
                                        onDate(dateKey(day));
                                        setDatePickerOpen(false);
                                    }}
                                />
                            </PopoverPopup>
                        </Popover>
                        <Button variant="outline" size="sm" onClick={() => onDate(today)}>
                            Today
                        </Button>
                        <Button variant="ghost" size="icon" aria-label={`Previous ${period}`} onClick={() => step(-1)}>
                            <ChevronLeft size={17} />
                        </Button>
                        <Button variant="ghost" size="icon" aria-label={`Next ${period}`} onClick={() => step(1)}>
                            <ChevronRight size={17} />
                        </Button>
                    </div>
                </div>
            </div>
            <div {...stylex.props(styles.calendarScroll)}>
                <div {...stylex.props(styles.calendarGrid, threeDays && styles.calendarShortGrid)}>
                    {days.slice(0, columns).map((date) => (
                        <div {...stylex.props(styles.calendarWeekday)} key={dateKey(date)}>
                            {formatDate(date, { weekday: 'short' })}
                        </div>
                    ))}
                    {days.map((date) => {
                        const key = dateKey(date);
                        return (
                            <section
                                {...stylex.props(
                                    styles.calendarDay,
                                    !month && styles.calendarRangeDay,
                                    month && date.getMonth() !== first.getMonth() && styles.outsideMonth,
                                    dropDay === key && styles.dropDay,
                                )}
                                key={key}
                                aria-label={formatDate(date, { dateStyle: 'full' })}
                                data-outside={month && date.getMonth() !== first.getMonth()}
                                onDragOver={(event) => {
                                    if (busy || !draggedTask.current || draggedTask.current.due_date === key) return;
                                    event.preventDefault();
                                    event.dataTransfer.dropEffect = 'move';
                                    if (dropDay !== key) setDropDay(key);
                                }}
                                onDragLeave={(event) => {
                                    if (
                                        event.relatedTarget instanceof Node &&
                                        event.currentTarget.contains(event.relatedTarget)
                                    )
                                        return;
                                    setDropDay((day) => (day === key ? undefined : day));
                                }}
                                onDrop={(event) => {
                                    const task = draggedTask.current;
                                    if (!task) return;
                                    event.preventDefault();
                                    draggedTask.current = null;
                                    setDropDay(undefined);
                                    if (!busy && task.due_date !== key) onReschedule(task, key);
                                }}
                            >
                                <div {...stylex.props(styles.dayHeader)}>
                                    <time
                                        {...stylex.props(styles.dayNumber, key === today && styles.todayNumber)}
                                        dateTime={key}
                                        aria-current={key === today ? 'date' : undefined}
                                    >
                                        {date.getDate()}
                                    </time>
                                    <Button
                                        type="button"
                                        variant="ghost"
                                        size="icon-xs"
                                        xstyle={[styles.dayAdd, threeDays && styles.calendarTouchAdd]}
                                        aria-label={`Add task on ${key}`}
                                        onClick={() => onAdd({ due_date: key })}
                                    >
                                        <Plus size={13} />
                                    </Button>
                                </div>
                                {tasks
                                    .filter((task) => task.due_date === key)
                                    .sort((a, b) => (a.due_time ?? '').localeCompare(b.due_time ?? ''))
                                    .map((task) => (
                                        <Button
                                            key={task.id}
                                            variant="secondary"
                                            size="xs"
                                            xstyle={[styles.calendarTask, priorityStyle(task.priority)]}
                                            data-priority={task.priority}
                                            draggable={!busy}
                                            onDragStart={(event) => {
                                                draggedTask.current = task;
                                                event.dataTransfer.effectAllowed = 'move';
                                                event.dataTransfer.setData('application/x-todo-task', String(task.id));
                                            }}
                                            onDragEnd={() => {
                                                draggedTask.current = null;
                                                setDropDay(undefined);
                                            }}
                                            onClick={() => onEdit(task)}
                                        >
                                            <span {...stylex.props(styles.calendarText)}>
                                                {task.due_time && `${task.due_time.slice(0, 5)} `}
                                                {task.title}
                                            </span>
                                        </Button>
                                    ))}
                            </section>
                        );
                    })}
                </div>
            </div>
        </section>
    );
}
