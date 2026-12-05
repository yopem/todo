import { CalendarDays, Check, ChevronLeft, ChevronRight, CircleCheck, ListTodo, Plus, Tag } from 'lucide-react';
import { useState } from 'react';
import { Button } from '../components/ui/button';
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

export function TaskRow({
    task,
    childrenCount,
    today,
    projects,
    labels,
    busy,
    onToggle,
    onEdit,
}: Omit<TaskContent, 'tasks' | 'onAdd'> & { task: Task; childrenCount: number }) {
    const project = projects.find((candidate) => candidate.id === task.project_id);
    return (
        <div className="task-row">
            <button
                className="task-check"
                data-priority={task.priority}
                aria-label={`${task.completed ? 'Reopen' : 'Complete'} ${task.title}`}
                disabled={busy}
                onClick={() => onToggle(task)}
            >
                <Check size={13} aria-hidden />
            </button>
            <button className="task-main" onClick={() => onEdit(task)}>
                <span className={task.completed ? 'task-title is-complete' : 'task-title'}>{task.title}</span>
                {task.description && <span className="task-description">{task.description}</span>}
                <span className="task-meta">
                    {task.due_date && (
                        <span data-overdue={!task.completed && task.due_date < today}>
                            <CalendarDays size={13} /> {dateLabel(task.due_date, today)}
                            {task.due_time && `, ${task.due_time.slice(0, 5)}`}
                        </span>
                    )}
                    {labels
                        .filter((label) => task.labels.includes(label.id))
                        .map((label) => (
                            <span key={label.id}>
                                <Tag size={12} style={{ color: label.color }} /> {label.name}
                            </span>
                        ))}
                    {project && (
                        <span className="task-project">
                            <i style={{ backgroundColor: project.color }} /> {project.name}
                        </span>
                    )}
                    {childrenCount > 0 && (
                        <span>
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
        <div className={board ? 'board-view' : 'task-groups'}>
            {groups.map((group) => {
                const sectionId = group.id;
                return (
                    <section className="task-group" key={group.date ?? group.id ?? 'main'}>
                        {group.name && (
                            <div className="group-heading">
                                <h2>
                                    {group.name} <span>{group.tasks.length}</span>
                                </h2>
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
                                childrenCount={content.tasks.filter((child) => child.parent_id === task.id).length}
                            />
                        ))}
                        {showAdd && group.name !== 'Overdue' && (
                            <button
                                className="inline-add"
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
                    </section>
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
        <div className="empty-tasks">
            <div className="empty-illustration" aria-hidden>
                <div className="paper paper-back" />
                <div className="paper paper-front">
                    <ListTodo size={34} strokeWidth={1.4} />
                </div>
                <span>
                    <CircleCheck size={26} fill="currentColor" stroke="var(--daymark-accent)" />
                </span>
            </div>
            <h2>{title}</h2>
            <p>{description}</p>
            {onAdd && (
                <Button variant="outline" onClick={onAdd}>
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
}: {
    date: string;
    onDate: (value: string) => void;
    today: string;
    tasks: Task[];
    onAdd: TaskActions['onAdd'];
    onEdit: TaskActions['onEdit'];
}) {
    const [period, setPeriod] = useState<'month' | 'week'>('month');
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
        <section className="calendar" aria-label={`${week ? 'Weekly' : 'Monthly'} calendar`}>
            <div className="calendar-toolbar">
                <h2 aria-live="polite">{title}</h2>
                <div className="calendar-nav">
                    <div className="layout-switch" role="group" aria-label="Calendar period">
                        <Button
                            variant={week ? 'ghost' : 'outline'}
                            size="sm"
                            aria-pressed={!week}
                            onClick={() => setPeriod('month')}
                        >
                            Month
                        </Button>
                        <Button
                            variant={week ? 'outline' : 'ghost'}
                            size="sm"
                            aria-pressed={week}
                            onClick={() => setPeriod('week')}
                        >
                            Week
                        </Button>
                    </div>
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
            <div className="calendar-scroll">
                <div className="calendar-grid" data-week={week}>
                    {days.slice(0, 7).map((date) => (
                        <div className="calendar-weekday" key={dateKey(date)}>
                            {formatDate(date, { weekday: 'short' })}
                        </div>
                    ))}
                    {days.map((date) => {
                        const key = dateKey(date);
                        return (
                            <section
                                className="calendar-day"
                                key={key}
                                aria-label={formatDate(date, { dateStyle: 'full' })}
                                data-outside={!week && date.getMonth() !== first.getMonth()}
                            >
                                <div className="calendar-day-heading">
                                    <time dateTime={key} aria-current={key === today ? 'date' : undefined}>
                                        {date.getDate()}
                                    </time>
                                    <button
                                        type="button"
                                        className="day-add"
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
                                            className="calendar-task"
                                            data-priority={task.priority}
                                            onClick={() => onEdit(task)}
                                        >
                                            <span>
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
