import * as stylex from '@stylexjs/stylex';
import { Text } from '../components/ui/text';
import { styles } from './editor.styles';
import { useForm } from '@inertiajs/react';
import { Plus, Trash2 } from 'lucide-react';
import { useState, type FormEvent, type ReactNode } from 'react';
import { Button } from '../components/ui/button';
import { Checkbox } from '../components/ui/checkbox';
import {
    Dialog,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogPanel,
    DialogPopup,
    DialogTitle,
} from '../components/ui/dialog';
import { Input } from '../components/ui/input';
import { Select, SelectItem, SelectPopup, SelectTrigger, SelectValue } from '../components/ui/select';
import { Textarea } from '../components/ui/textarea';
import { colors, type Task, type TaskDraft, type WorkspaceData } from './domain';

export type EntryEditor = {
    kind: 'project' | 'section' | 'label';
    id?: number;
    projectId?: number;
    name?: string;
    color?: string;
};

export function WorkspaceDialog({
    title,
    description,
    onClose,
    children,
}: {
    title: string;
    description?: string;
    onClose: () => void;
    children: ReactNode;
}) {
    return (
        <Dialog
            open
            onOpenChange={(open) => {
                if (!open) onClose();
            }}
        >
            <DialogPopup>
                <DialogHeader>
                    <DialogTitle>{title}</DialogTitle>
                    {description && <DialogDescription>{description}</DialogDescription>}
                </DialogHeader>
                {children}
            </DialogPopup>
        </Dialog>
    );
}

function FieldErrors({ errors }: { errors: Record<string, string | undefined> }) {
    const messages = Object.values(errors).filter(Boolean);
    return (
        messages.length > 0 && (
            <ul role="alert" {...stylex.props(styles.errors)}>
                {messages.map((message, index) => (
                    <li key={`${index}:${message}`}>{message}</li>
                ))}
            </ul>
        )
    );
}

function DeleteAction({ noun, onDelete, busy }: { noun: string; onDelete: () => void; busy: boolean }) {
    const [confirm, setConfirm] = useState(false);
    return confirm ? (
        <Button type="button" variant="destructive" onClick={onDelete} disabled={busy}>
            Confirm delete {noun}
        </Button>
    ) : (
        <Button type="button" variant="ghost" onClick={() => setConfirm(true)} disabled={busy}>
            <Trash2 size={15} /> Delete {noun}
        </Button>
    );
}

function Choice({
    id,
    value,
    onChange,
    options,
}: {
    id: string;
    value: string;
    onChange: (value: string) => void;
    options: { value: string; label: string }[];
}) {
    return (
        <Select
            items={options}
            value={value}
            onValueChange={(next) => {
                if (typeof next === 'string') onChange(next);
            }}
        >
            <SelectTrigger id={id}>
                <SelectValue />
            </SelectTrigger>
            <SelectPopup>
                {options.map((option) => (
                    <SelectItem key={option.value} value={option.value}>
                        {option.label}
                    </SelectItem>
                ))}
            </SelectPopup>
        </Select>
    );
}

export function TaskEditor({
    task,
    draft,
    data,
    onClose,
    onAddChild,
    onEditChild,
}: {
    task?: Task;
    draft: TaskDraft;
    data: WorkspaceData;
    onClose: () => void;
    onAddChild: (parent: Task) => void;
    onEditChild: (child: Task) => void;
}) {
    const form = useForm<TaskDraft>(draft);
    const fields = form.data;
    const children = task ? data.tasks.filter((child) => child.parent_id === task.id) : [];
    const parent = data.tasks.find((candidate) => candidate.id === fields.parent_id);
    const projectOptions = [
        { value: 'none', label: 'Inbox' },
        ...data.projects.map((project) => ({ value: String(project.id), label: project.name })),
    ];
    const sectionOptions = [
        { value: 'none', label: 'No section' },
        ...data.sections
            .filter((section) => section.project_id === fields.project_id)
            .map((section) => ({ value: String(section.id), label: section.name })),
    ];
    const priorities = [1, 2, 3, 4].map((priority) => ({
        value: String(priority),
        label: priority === 4 ? 'P4 · Normal' : `P${priority}`,
    }));
    const options = { preserveScroll: true, onSuccess: onClose };

    function save(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        if (task) form.patch(`/tasks/${task.id}`, options);
        else form.post('/tasks', options);
    }

    return (
        <WorkspaceDialog
            title={task ? 'Edit task' : parent ? 'Add subtask' : 'Add task'}
            description={parent ? `Part of ${parent.title}` : undefined}
            onClose={onClose}
        >
            <form onSubmit={save}>
                <DialogPanel xstyle={styles.fields}>
                    <FieldErrors errors={form.errors} />
                    <div {...stylex.props(styles.field)}>
                        <label {...stylex.props(styles.label)} htmlFor="task-title">
                            Task name
                        </label>
                        <Input
                            id="task-title"
                            value={fields.title}
                            required
                            maxLength={255}
                            placeholder="What needs to get done?"
                            onChange={(event) => form.setData('title', event.target.value)}
                        />
                    </div>
                    <div {...stylex.props(styles.field)}>
                        <label {...stylex.props(styles.label)} htmlFor="task-description">
                            Description
                        </label>
                        <Textarea
                            id="task-description"
                            value={fields.description ?? ''}
                            placeholder="Add details"
                            onChange={(event) => form.setData('description', event.target.value || null)}
                        />
                    </div>
                    {!parent && (
                        <div {...stylex.props(styles.pair)}>
                            <div {...stylex.props(styles.field)}>
                                <label {...stylex.props(styles.label)} htmlFor="task-project">
                                    Project
                                </label>
                                <Choice
                                    id="task-project"
                                    value={String(fields.project_id ?? 'none')}
                                    onChange={(value) =>
                                        form.setData({
                                            ...fields,
                                            project_id: value === 'none' ? null : Number(value),
                                            section_id: null,
                                        })
                                    }
                                    options={projectOptions}
                                />
                            </div>
                            <div {...stylex.props(styles.field)}>
                                <label {...stylex.props(styles.label)} htmlFor="task-section">
                                    Section
                                </label>
                                <Choice
                                    id="task-section"
                                    value={String(fields.section_id ?? 'none')}
                                    onChange={(value) =>
                                        form.setData('section_id', value === 'none' ? null : Number(value))
                                    }
                                    options={sectionOptions}
                                />
                            </div>
                        </div>
                    )}
                    <div {...stylex.props(styles.pair)}>
                        <div {...stylex.props(styles.field)}>
                            <label {...stylex.props(styles.label)} htmlFor="task-date">
                                Date
                            </label>
                            <Input
                                id="task-date"
                                type="date"
                                value={fields.due_date ?? ''}
                                onChange={(event) => {
                                    const date = event.target.value || null;
                                    form.setData({
                                        ...fields,
                                        due_date: date,
                                        due_time: date ? fields.due_time : null,
                                    });
                                }}
                            />
                        </div>
                        <div {...stylex.props(styles.field)}>
                            <label {...stylex.props(styles.label)} htmlFor="task-time">
                                Time
                            </label>
                            <Input
                                id="task-time"
                                type="time"
                                disabled={!fields.due_date}
                                value={fields.due_time?.slice(0, 5) ?? ''}
                                onChange={(event) => form.setData('due_time', event.target.value || null)}
                            />
                        </div>
                    </div>
                    <div {...stylex.props(styles.field)}>
                        <label {...stylex.props(styles.label)} htmlFor="task-priority">
                            Priority
                        </label>
                        <Choice
                            id="task-priority"
                            value={String(fields.priority)}
                            onChange={(value) => form.setData('priority', Number(value))}
                            options={priorities}
                        />
                    </div>
                    {data.labels.length > 0 && (
                        <fieldset {...stylex.props(styles.labels)}>
                            <legend {...stylex.props(styles.label)}>Labels</legend>
                            <div {...stylex.props(styles.checks)}>
                                {data.labels.map((label) => (
                                    <label key={label.id} {...stylex.props(styles.checkLabel)}>
                                        <Checkbox
                                            checked={fields.labels.includes(label.id)}
                                            onCheckedChange={(checked) =>
                                                form.setData(
                                                    'labels',
                                                    checked
                                                        ? [...fields.labels, label.id]
                                                        : fields.labels.filter((id) => id !== label.id),
                                                )
                                            }
                                        />
                                        {label.name}
                                    </label>
                                ))}
                            </div>
                        </fieldset>
                    )}
                    {task && (
                        <>
                            <label {...stylex.props(styles.checkLabel)}>
                                <Checkbox
                                    checked={fields.completed}
                                    onCheckedChange={(checked) => form.setData('completed', checked === true)}
                                />{' '}
                                Completed
                            </label>
                            {!parent && (
                                <section aria-label="Subtasks">
                                    {children.length > 0 && (
                                        <ul {...stylex.props(styles.subtasks)}>
                                            {children.map((child) => (
                                                <li key={child.id}>
                                                    <button
                                                        type="button"
                                                        {...stylex.props(styles.result)}
                                                        onClick={() => onEditChild(child)}
                                                    >
                                                        {child.completed ? '✓ ' : ''}
                                                        {child.title}
                                                    </button>
                                                </li>
                                            ))}
                                        </ul>
                                    )}
                                    <Button type="button" variant="outline" onClick={() => onAddChild(task)}>
                                        <Plus size={15} /> Add subtask
                                    </Button>
                                </section>
                            )}
                        </>
                    )}
                </DialogPanel>
                <DialogFooter>
                    {task && (
                        <DeleteAction
                            noun="task"
                            busy={form.processing}
                            onDelete={() => form.delete(`/tasks/${task.id}`, options)}
                        />
                    )}
                    <Button type="button" variant="outline" onClick={onClose}>
                        Cancel
                    </Button>
                    <Button type="submit" disabled={form.processing}>
                        {task ? 'Save changes' : 'Add task'}
                    </Button>
                </DialogFooter>
            </form>
        </WorkspaceDialog>
    );
}

export function NameEditor({ entry, onClose }: { entry: EntryEditor; onClose: () => void }) {
    const { kind, id, projectId } = entry;
    const initial =
        kind === 'section'
            ? { name: entry.name ?? '', project_id: projectId }
            : { name: entry.name ?? '', color: entry.color ?? colors[0][0] };
    const form = useForm<{ name: string; color?: string; project_id?: number }>(initial);
    const url = `/${kind}s`;
    const options = { preserveScroll: true, onSuccess: onClose };
    const title = `${id ? 'Edit' : 'Add'} ${kind}`;
    function save(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        if (id) form.patch(`${url}/${id}`, options);
        else form.post(url, options);
    }
    return (
        <WorkspaceDialog title={title} onClose={onClose}>
            <form onSubmit={save}>
                <DialogPanel xstyle={styles.fields}>
                    <FieldErrors errors={form.errors} />
                    <div {...stylex.props(styles.field)}>
                        <label {...stylex.props(styles.label)} htmlFor="entry-name">
                            Name
                        </label>
                        <Input
                            id="entry-name"
                            value={form.data.name}
                            required
                            maxLength={100}
                            onChange={(event) => form.setData('name', event.target.value)}
                        />
                    </div>
                    {kind !== 'section' && (
                        <div {...stylex.props(styles.field)}>
                            <label {...stylex.props(styles.label)} htmlFor="entry-color">
                                Color
                            </label>
                            <Choice
                                id="entry-color"
                                value={form.data.color ?? colors[0][0]}
                                onChange={(color) => form.setData('color', color)}
                                options={colors.map(([value, label]) => ({ value, label }))}
                            />
                        </div>
                    )}
                    {id && kind === 'project' && (
                        <Text xstyle={styles.note}>Deleting this project also deletes its sections and tasks.</Text>
                    )}
                    {id && kind === 'section' && (
                        <Text xstyle={styles.note}>
                            Deleting this section moves its tasks to the main project list.
                        </Text>
                    )}
                </DialogPanel>
                <DialogFooter>
                    {id && (
                        <DeleteAction
                            noun={kind}
                            busy={form.processing}
                            onDelete={() => form.delete(`${url}/${id}`, options)}
                        />
                    )}
                    <Button type="button" variant="outline" onClick={onClose}>
                        Cancel
                    </Button>
                    <Button type="submit" disabled={form.processing}>
                        {id ? 'Save changes' : title}
                    </Button>
                </DialogFooter>
            </form>
        </WorkspaceDialog>
    );
}

export function SearchDialog({
    tasks,
    onClose,
    onEdit,
}: {
    tasks: Task[];
    onClose: () => void;
    onEdit: (task: Task) => void;
}) {
    const [query, setQuery] = useState('');
    const clean = query.trim().toLocaleLowerCase();
    const results = clean
        ? tasks.filter((task) => `${task.title}\n${task.description ?? ''}`.toLocaleLowerCase().includes(clean))
        : [];
    return (
        <WorkspaceDialog title="Search tasks" onClose={onClose}>
            <DialogPanel xstyle={styles.fields}>
                <Input
                    aria-label="Search tasks by name or description"
                    value={query}
                    onChange={(event) => setQuery(event.target.value)}
                    placeholder="Search by name or description"
                />
                <div aria-live="polite" {...stylex.props(styles.results)}>
                    {clean && results.length === 0 && <Text xstyle={styles.note}>No matching tasks.</Text>}
                    {results.map((task) => (
                        <button
                            type="button"
                            {...stylex.props(styles.result)}
                            key={task.id}
                            onClick={() => onEdit(task)}
                        >
                            {task.title}
                            {task.completed && <small {...stylex.props(styles.completedResult)}>Completed</small>}
                        </button>
                    ))}
                </div>
            </DialogPanel>
        </WorkspaceDialog>
    );
}
