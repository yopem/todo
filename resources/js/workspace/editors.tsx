import { useForm } from '@inertiajs/react';
import * as stylex from '@stylexjs/stylex';
import { Plus, Trash2 } from 'lucide-react';
import { useState, type FormEvent, type ReactNode } from 'react';

import { Box } from '@/components/ui/box';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import {
    Dialog,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogPanel,
    DialogPopup,
    DialogTitle,
} from '@/components/ui/dialog';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectItem, SelectPopup, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Text } from '@/components/ui/text';
import { Textarea } from '@/components/ui/textarea';

import { colors, type Task, type TaskDraft, type WorkspaceData } from './domain';
import { styles } from './editor.styles';

export interface EntryEditor {
    kind: 'project' | 'section' | 'label';
    id?: number;
    projectId?: number;
    name?: string;
    color?: string;
}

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
            <Box render={<ul />} role="alert" xstyle={styles.errors}>
                {messages.map((message, index) => (
                    <Box render={<li />} key={`${index}:${message}`}>
                        {message}
                    </Box>
                ))}
            </Box>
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
                const selected = options.find((option) => option.value === next);

                if (selected) onChange(selected.value);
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
    onEditTask,
}: {
    task?: Task;
    draft: TaskDraft;
    data: WorkspaceData;
    onClose: () => void;
    onAddChild: (parent: Task) => void;
    onEditTask: (task: Task) => void;
}) {
    const form = useForm<TaskDraft>(draft);
    const fields = form.data;

    const children = task ? data.tasks.filter((child) => child.parent_id === task.id) : [];

    const parent = data.tasks.find((candidate) => candidate.id === fields.parent_id);

    const projectOptions = [
        { value: 'none', label: 'Inbox' },
        ...data.projects.map((project) => ({
            value: String(project.id),
            label: project.name,
        })),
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

    const options = {
        preserveScroll: true,
        onSuccess: () => (parent ? onEditTask(parent) : onClose()),
    };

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
                    <Box xstyle={styles.field}>
                        <Label htmlFor="task-title">Task name</Label>
                        <Input
                            id="task-title"
                            value={fields.title}
                            required
                            maxLength={255}
                            placeholder="What needs to get done?"
                            onChange={(event) => form.setData('title', event.target.value)}
                        />
                    </Box>
                    <Box xstyle={styles.field}>
                        <Label htmlFor="task-description">Description</Label>
                        <Textarea
                            id="task-description"
                            value={fields.description ?? ''}
                            placeholder="Add details"
                            onChange={(event) => form.setData('description', event.target.value || null)}
                        />
                    </Box>
                    {!parent && (
                        <Box xstyle={styles.pair}>
                            <Box xstyle={styles.field}>
                                <Label htmlFor="task-project">Project</Label>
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
                            </Box>
                            <Box xstyle={styles.field}>
                                <Label htmlFor="task-section">Section</Label>
                                <Choice
                                    id="task-section"
                                    value={String(fields.section_id ?? 'none')}
                                    onChange={(value) =>
                                        form.setData('section_id', value === 'none' ? null : Number(value))
                                    }
                                    options={sectionOptions}
                                />
                            </Box>
                        </Box>
                    )}
                    <Box xstyle={styles.pair}>
                        <Box xstyle={styles.field}>
                            <Label htmlFor="task-date">Date</Label>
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
                        </Box>
                        <Box xstyle={styles.field}>
                            <Label htmlFor="task-time">Time</Label>
                            <Input
                                id="task-time"
                                type="time"
                                disabled={!fields.due_date}
                                value={fields.due_time?.slice(0, 5) ?? ''}
                                onChange={(event) => form.setData('due_time', event.target.value || null)}
                            />
                        </Box>
                    </Box>
                    <Box xstyle={styles.field}>
                        <Label htmlFor="task-priority">Priority</Label>
                        <Choice
                            id="task-priority"
                            value={String(fields.priority)}
                            onChange={(value) => form.setData('priority', Number(value))}
                            options={priorities}
                        />
                    </Box>
                    {data.labels.length > 0 && (
                        <fieldset {...stylex.props(styles.labels)}>
                            <legend>Labels</legend>
                            <Box xstyle={styles.checks}>
                                {data.labels.map((label) => (
                                    <Label key={label.id}>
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
                                    </Label>
                                ))}
                            </Box>
                        </fieldset>
                    )}
                    {task && (
                        <>
                            <Label>
                                <Checkbox
                                    checked={fields.completed}
                                    onCheckedChange={(checked) => form.setData('completed', checked === true)}
                                />{' '}
                                Completed
                            </Label>
                            {!parent && (
                                <Box render={<section />} aria-label="Subtasks">
                                    {children.length > 0 && (
                                        <Box render={<ul />} xstyle={styles.subtasks}>
                                            {children.map((child) => (
                                                <Box render={<li />} key={child.id}>
                                                    <Button
                                                        type="button"
                                                        variant="ghost"
                                                        size="sm"
                                                        xstyle={styles.result}
                                                        onClick={() => onEditTask(child)}
                                                    >
                                                        {child.completed ? '✓ ' : ''}
                                                        {child.title}
                                                    </Button>
                                                </Box>
                                            ))}
                                        </Box>
                                    )}
                                    <Button type="button" variant="outline" onClick={() => onAddChild(task)}>
                                        <Plus size={15} /> Add subtask
                                    </Button>
                                </Box>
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
                    <Box xstyle={styles.field}>
                        <Label htmlFor="entry-name">Name</Label>
                        <Input
                            id="entry-name"
                            value={form.data.name}
                            required
                            maxLength={100}
                            onChange={(event) => form.setData('name', event.target.value)}
                        />
                    </Box>
                    {kind !== 'section' && (
                        <Box xstyle={styles.field}>
                            <Label htmlFor="entry-color">Color</Label>
                            <Choice
                                id="entry-color"
                                value={form.data.color ?? colors[0][0]}
                                onChange={(color) => form.setData('color', color)}
                                options={colors.map(([value, label]) => ({ value, label }))}
                            />
                        </Box>
                    )}
                    {id && kind === 'project' && (
                        <Text tone="muted" size="small">
                            Deleting this project also deletes its sections and tasks.
                        </Text>
                    )}
                    {id && kind === 'section' && (
                        <Text tone="muted" size="small">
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
                <Box aria-live="polite" xstyle={styles.results}>
                    {clean && results.length === 0 && (
                        <Text tone="muted" size="small">
                            No matching tasks.
                        </Text>
                    )}
                    {results.map((task) => (
                        <Button
                            type="button"
                            variant="ghost"
                            size="sm"
                            xstyle={styles.result}
                            key={task.id}
                            onClick={() => onEdit(task)}
                        >
                            {task.title}
                            {task.completed && <small {...stylex.props(styles.completedResult)}>Completed</small>}
                        </Button>
                    ))}
                </Box>
            </DialogPanel>
        </WorkspaceDialog>
    );
}
