import * as stylex from '@stylexjs/stylex';
import { Box } from '../components/ui/box';
import { Heading } from '../components/ui/heading';
import { Text } from '../components/ui/text';
import { styles } from './views.styles';
import { CalendarDays, Check, ChevronLeft, ChevronRight, CircleCheck, ListTodo, Plus, Tag } from 'lucide-react';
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
            <button
                {...stylex.props(styles.control, styles.check, priorityStyle(task.priority))}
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
            </button>
            <button {...stylex.props(styles.control, styles.taskButton)} onClick={() => onEdit(task)}>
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
            </button>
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
                                <Heading xstyle={styles.groupTitle}>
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
                            <button
                                {...stylex.props(styles.control, styles.add)}
                                onClick={() =>
                                    content.onAdd({
                                        section_id: group.id,
                                        ...(group.date ? { due_date: group.date } : {}),
                                    })
                                }
                            >
                                <Plus size={16} /> Add task
                            </button>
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
        <div {...stylex.props(styles.empty)}>
            <div {...stylex.props(styles.art)} aria-hidden>
                <div {...stylex.props(styles.paper, styles.paperBack)} />
                <div {...stylex.props(styles.paper, styles.paperFront)}>
                    <ListTodo size={34} strokeWidth={1.4} />
                </div>
                <span {...stylex.props(styles.paperStamp)}>
                    <CircleCheck size={26} fill="currentColor" {...stylex.props(styles.stampIcon)} />
                </span>
            </div>
            <Heading xstyle={styles.emptyTitle}>{title}</Heading>
            <Text xstyle={styles.emptyText}>{description}</Text>
            {onAdd && (
                <Button variant="outline" xstyle={styles.emptyButton} onClick={onAdd}>
                    <Plus size={16} /> Add a task
                </Button>
            )}
        </div>
    );
}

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
    const [period, setPeriod] = useState<'month' | 'week'>('month');
    const [datePickerOpen, setDatePickerOpen] = useState(false);
    const week = period === 'week';
    const anchor = fromDateKey(date);
    const first = week ? anchor : new Date(anchor.getFullYear(), anchor.getMonth(), 1);
    const offset = (first.getDay() + 6) % 7;
    const start = addDays(first, -offset);
    const days = Array.from({ length: week ? 7 : 42 }, (_, index) => addDays(start, index));
    const title = week
        ? new Intl.DateTimeFormat(undefined, { month: 'short', day: 'numeric', year: 'numeric' }).formatRange(
              start,
              addDays(start, 6),
          )
        : formatDate(first, { month: 'long', year: 'numeric' });
    function step(delta: number) {
        const next = week ? addDays(anchor, delta * 7) : new Date(first.getFullYear(), first.getMonth() + delta, 1);
        onDate(dateKey(next));
    }
    return (
        <section aria-label={`${week ? 'Weekly' : 'Monthly'} calendar`}>
            <div {...stylex.props(styles.calendarBar)}>
                <Heading xstyle={styles.calendarTitle} aria-live="polite">
                    {title}
                </Heading>
                <div {...stylex.props(styles.calendarNav)}>
                    <div {...stylex.props(styles.periodSwitch)} role="group" aria-label="Calendar period">
                        <Button
                            variant={week ? 'ghost' : 'outline'}
                            size="sm"
                            xstyle={styles.periodButton}
                            aria-pressed={!week}
                            onClick={() => setPeriod('month')}
                        >
                            Month
                        </Button>
                        <Button
                            variant={week ? 'outline' : 'ghost'}
                            size="sm"
                            xstyle={styles.periodButton}
                            aria-pressed={week}
                            onClick={() => setPeriod('week')}
                        >
                            Week
                        </Button>
                    </div>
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
            <div {...stylex.props(styles.calendarScroll)}>
                <div {...stylex.props(styles.calendarGrid)} data-week={week}>
                    {days.slice(0, 7).map((date) => (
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
                                    week && styles.calendarWeekDay,
                                    !week && date.getMonth() !== first.getMonth() && styles.outsideMonth,
                                    dropDay === key && styles.dropDay,
                                )}
                                key={key}
                                aria-label={formatDate(date, { dateStyle: 'full' })}
                                data-outside={!week && date.getMonth() !== first.getMonth()}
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
                                    <button
                                        type="button"
                                        {...stylex.props(styles.control, styles.dayAdd)}
                                        aria-label={`Add task on ${key}`}
                                        onClick={() => onAdd({ due_date: key })}
                                    >
                                        <Plus size={13} />
                                    </button>
                                </div>
                                {tasks
                                    .filter((task) => task.due_date === key)
                                    .sort((a, b) => (a.due_time ?? '').localeCompare(b.due_time ?? ''))
                                    .map((task) => (
                                        <button
                                            key={task.id}
                                            {...stylex.props(
                                                styles.control,
                                                styles.calendarTask,
                                                priorityStyle(task.priority),
                                            )}
                                            data-priority={task.priority}
                                            draggable={!busy}
                                            onDragStart={(event) => {
                                                draggedTask.current = task;
                                                event.dataTransfer.effectAllowed = 'move';
                                                event.dataTransfer.setData(
                                                    'application/x-daymark-task',
                                                    String(task.id),
                                                );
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
                                        </button>
                                    ))}
                            </section>
                        );
                    })}
                </div>
            </div>
        </section>
    );
}
