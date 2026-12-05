import * as stylex from '@stylexjs/stylex';
import { tokens } from '../styles/tokens.stylex';

export const styles = stylex.create({
    accent: (color: string) => ({ color }),
    projectColor: (color: string) => ({ backgroundColor: color }),
    normalPriority: { color: tokens['--priority-4'], borderColor: tokens['--priority-4'] },
    control: {
        cursor: 'pointer',
        outline: { default: null, ':focus-visible': `2px solid ${tokens['--ring']}` },
        outlineOffset: 2,
    },

    checkIconVisible: {
        opacity: 1,
    },
    priority1: {
        color: tokens['--priority-1'],
        borderColor: tokens['--priority-1'],
    },
    priority2: {
        color: tokens['--priority-2'],
        borderColor: tokens['--priority-2'],
    },
    priority3: {
        color: tokens['--priority-3'],
        borderColor: tokens['--priority-3'],
    },
    periodSwitch: {
        display: 'flex',
        padding: '3px',
        gap: '3px',
        borderRadius: '10px',
        background: tokens['--sidebar'],
    },
    groups: {
        display: 'grid',
        gap: '18px',
    },
    group: {
        minWidth: 0,
    },
    groupHeader: {
        display: 'flex',
        justifyContent: 'space-between',
        alignItems: 'center',
        minHeight: '37px',
        borderBottom: `1px solid ${tokens['--sidebar-border']}`,
    },
    groupCount: {
        fontSize: '11px',
        marginLeft: '4px',
        fontWeight: 500,
        color: tokens['--muted-foreground'],
    },
    row: {
        display: 'flex',
        gap: '10px',
        alignItems: 'flex-start',
        borderBottom: `1px solid ${tokens['--sidebar-border']}`,
        padding: '11px 4px',
        background: {
            default: null,
            ':hover': tokens['--muted'],
        },
    },
    check: {
        border: `1px solid ${tokens['--priority-4']}`,
        color: tokens['--priority-4'],
        marginTop: '2px',
        width: '20px',
        height: '20px',
        display: 'grid',
        placeItems: 'center',
        borderRadius: '50%',
        flex: '0 0 auto',
    },
    calendarTask: {
        display: 'block',
        maxWidth: '100%',
        background: tokens['--sidebar-accent'],
        borderLeft: `2px solid ${tokens['--priority-4']}`,
        color: tokens['--foreground'],
        textAlign: 'left',
        borderRadius: '4px',
        padding: '3px 4px',
        marginBottom: '3px',
        fontSize: '11px',
    },
    checkIcon: {
        opacity: 0,
    },
    taskButton: {
        textAlign: 'left',
        display: 'grid',
        gap: '3px',
        flex: '1',
    },
    taskTitle: {
        overflowWrap: 'anywhere',
    },
    complete: {
        textDecoration: 'line-through',
        color: tokens['--muted-foreground'],
    },
    description: {
        color: tokens['--muted-foreground'],
        fontSize: '12px',
        overflowWrap: 'anywhere',
        whiteSpace: 'pre-line',
    },
    meta: {
        display: {
            default: 'flex',
            ':empty': 'none',
        },
        flexWrap: 'wrap',
        gap: '4px 11px',
        color: tokens['--muted-foreground'],
        fontSize: '11px',
    },
    metaItem: {
        display: 'flex',
        alignItems: 'center',
        gap: '4px',
        overflowWrap: 'anywhere',
    },
    overdue: {
        color: tokens['--priority-1'],
    },
    projectDot: {
        width: '6px',
        height: '6px',
        borderRadius: '100%',
        flexShrink: 0,
    },
    add: {
        display: 'flex',
        alignItems: 'center',
        gap: '7px',
        color: tokens['--primary'],
        minHeight: '38px',
        fontSize: '0.875rem',
        padding: '0 4px',
        borderRadius: '6px',
        textDecoration: {
            default: null,
            ':hover': 'underline',
        },
    },
    board: {
        display: 'grid',
        gridAutoColumns: 'minmax(218px, 1fr)',
        gridAutoFlow: 'column',
        overflowX: 'auto',
        gap: '12px',
        paddingBottom: '12px',
    },
    boardGroup: {
        minHeight: '163px',
        border: `1px solid ${tokens['--sidebar-border']}`,
        borderRadius: '9px',
        padding: '4px 10px 8px',
        background: tokens['--sidebar'],
    },
    boardRow: {
        background: tokens['--background'],
        border: `1px solid ${tokens['--sidebar-border']}`,
        borderRadius: '7px',
        marginTop: '8px',
        padding: '9px 7px',
    },
    calendarBar: {
        flexWrap: 'wrap',
        display: 'flex',
        justifyContent: 'space-between',
        alignItems: 'center',
        gap: '10px',
        paddingBottom: '12px',
    },
    calendarNav: {
        display: 'flex',
        alignItems: 'center',
        gap: '2px',
    },
    calendarScroll: {
        overflowX: 'auto',
        border: `1px solid ${tokens['--sidebar-border']}`,
        borderRadius: '10px',
    },
    calendarGrid: {
        minWidth: '630px',
        display: 'grid',
        gridTemplateColumns: 'repeat(7, minmax(0, 1fr))',
        gap: '1px',
        background: tokens['--sidebar-border'],
    },
    calendarWeekday: {
        padding: '8px',
        color: tokens['--muted-foreground'],
        fontSize: '11px',
        background: tokens['--sidebar'],
    },
    calendarDay: {
        minHeight: '89px',
        padding: '6px',
        background: tokens['--background'],
    },
    dropDay: {
        boxShadow: `inset 0 0 0 2px ${tokens['--primary']}`,
    },
    calendarWeekDay: {
        minHeight: '216px',
    },
    outsideMonth: {
        background: tokens['--sidebar'],
        color: tokens['--muted-foreground'],
    },
    dayHeader: {
        display: 'flex',
        justifyContent: 'space-between',
        alignItems: 'center',
        marginBottom: '4px',
    },
    dayNumber: {
        height: '23px',
        width: '23px',
        display: 'grid',
        placeItems: 'center',
        fontSize: '11px',
        borderRadius: '6px',
    },
    dayAdd: {
        height: '23px',
        width: '23px',
        display: 'grid',
        placeItems: 'center',
        fontSize: '11px',
        borderRadius: '6px',
        color: {
            default: tokens['--muted-foreground'],
            ':hover': tokens['--primary'],
        },
        background: {
            default: null,
            ':hover': tokens['--sidebar-accent'],
        },
    },
    todayNumber: {
        fontWeight: 660,
        background: tokens['--sidebar-accent'],
        color: tokens['--primary'],
    },
    calendarText: {
        display: 'block',
        overflow: 'hidden',
        textOverflow: 'ellipsis',
        whiteSpace: 'nowrap',
    },
    periodButton: {
        paddingInline: {
            default: null,
            '@media (max-width: 410px)': '5px',
        },
    },
});
