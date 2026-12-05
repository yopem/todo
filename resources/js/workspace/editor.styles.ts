import * as stylex from '@stylexjs/stylex';
import { tokens } from '../styles/tokens.stylex';

export const styles = stylex.create({
    fields: {
        display: 'grid',
        gap: '13px',
    },
    field: {
        display: 'grid',
        gap: '5px',
    },
    pair: {
        display: 'grid',
        gridTemplateColumns: 'repeat(2, minmax(0, 1fr))',
        gap: '12px',
    },
    labels: {
        border: '0',
    },
    checks: {
        display: 'flex',
        flexWrap: 'wrap',
        gap: '8px 15px',
        paddingTop: '6px',
    },
    errors: {
        color: tokens['--priority-1'],
        marginBottom: '8px',
        fontSize: '13px',
    },
    subtasks: {
        display: 'grid',
        gap: '6px',
        marginBottom: '7px',
    },
    results: {
        display: 'grid',
        gap: '6px',
    },
    result: {
        justifyContent: 'flex-start',
        textAlign: 'start',
        whiteSpace: 'normal',
        overflowWrap: 'anywhere',
    },
    completedResult: {
        marginLeft: '8px',
        color: tokens['--muted-foreground'],
    },
});
