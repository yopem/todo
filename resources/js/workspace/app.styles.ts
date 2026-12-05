import * as stylex from '@stylexjs/stylex';
import { tokens } from '../styles/tokens.stylex';

export const styles = stylex.create({
    accent: (color: string) => ({ color }),

    control: {
        cursor: 'pointer',
        outline: {
            default: null,
            ':focus-visible': `2px solid ${tokens['--ring']}`,
        },
        outlineOffset: {
            default: null,
            ':focus-visible': '2px',
        },
    },
    shell: {
        minHeight: '100dvh',
        display: 'grid',
        gridTemplateColumns: {
            default: '244px minmax(0, 1fr)',
            '@media (max-width: 720px)': 'minmax(0, 1fr)',
        },
    },
    skipLink: {
        position: 'fixed',
        zIndex: 20,
        inset: '8px auto auto 8px',
        padding: '8px 12px',
        background: tokens['--background'],
        borderRadius: '6px',
        transform: {
            default: 'translateY(-150%)',
            ':focus': 'translateY(0)',
        },
    },
    mobileMenu: {
        display: {
            default: 'none',
            '@media (max-width: 720px)': 'block',
        },
    },
    main: {
        minWidth: 0,
    },
    bar: {
        display: 'flex',
        justifyContent: 'space-between',
        gap: '12px',
        alignItems: 'center',
        padding: {
            default: '0 27px',
            '@media (max-width: 720px)': '0 12px',
        },
        borderBottom: `1px solid ${tokens['--sidebar-border']}`,
        minHeight: {
            default: '62px',
            '@media (max-width: 720px)': '54px',
        },
    },
    location: {
        display: 'flex',
        alignItems: 'center',
        gap: {
            default: '9px',
            '@media (max-width: 720px)': '5px',
        },
        minWidth: 0,
        color: tokens['--muted-foreground'],
        fontSize: '0.875rem',
    },
    tools: {
        display: 'flex',
        alignItems: 'center',
        gap: '9px',
        minWidth: 0,
    },
    locationName: {
        color: tokens['--foreground'],
        overflow: 'hidden',
        whiteSpace: 'nowrap',
        textOverflow: 'ellipsis',
    },
    locationIcon: {
        flexShrink: 0,
        display: {
            default: null,
            '@media (max-width: 720px)': 'none',
        },
    },
    layoutSwitch: {
        display: 'flex',
        padding: '3px',
        gap: '3px',
        borderRadius: '10px',
        background: tokens['--sidebar'],
    },
    content: {
        paddingBlock: `calc(${tokens['--spacing']} * 8)`,
        paddingInline: {
            default: `calc(${tokens['--spacing']} * 8)`,
            '@media (max-width: 720px)': `calc(${tokens['--spacing']} * 4)`,
        },
    },
    headingRow: {
        display: 'flex',
        justifyContent: 'space-between',
        alignItems: {
            default: 'center',
            '@media (max-width: 720px)': 'flex-start',
        },
        gap: {
            default: '20px',
            '@media (max-width: 720px)': '12px',
        },
        paddingBottom: {
            default: '29px',
            '@media (max-width: 720px)': '18px',
        },
        flexWrap: {
            default: null,
            '@media (max-width: 720px)': 'wrap',
        },
    },
    title: {
        display: 'flex',
        alignItems: 'center',
        gap: '8px',
        overflowWrap: 'anywhere',
    },
    titleIcon: {
        flexShrink: 0,
    },
    subtitle: {
        marginBlockStart: tokens['--spacing'],
    },
    actions: {
        display: 'flex',
        flexWrap: 'wrap',
        justifyContent: 'end',
        gap: '8px',
        flexShrink: 0,
    },
    body: {
        display: 'grid',
        gap: '24px',
    },
    todayBody: {
        gridTemplateColumns: {
            default: 'minmax(0, 1fr) 274px',
            '@media (max-width: 1120px)': 'minmax(0, 1fr)',
        },
        alignItems: 'start',
    },
    summary: {
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'space-between',
        color: tokens['--muted-foreground'],
        padding: '11px 1px 13px',
        borderBottom: `1px solid ${tokens['--sidebar-border']}`,
        fontSize: '0.875rem',
    },
    summaryRow: {
        display: 'flex',
        alignItems: 'center',
        gap: '8px',
    },
    summaryTitle: {
        color: tokens['--foreground'],
    },
    week: {
        border: `1px solid ${tokens['--sidebar-border']}`,
        background: tokens['--card'],
        borderRadius: tokens['--radius'],
        maxWidth: {
            default: null,
            '@media (max-width: 1120px)': '345px',
        },
    },
    weekHeader: {
        display: 'flex',
        alignItems: 'center',
        gap: '8px',
        padding: '15px 15px 11px',
        color: tokens['--primary'],
    },
    weekTitle: {
        fontWeight: 620,
        fontSize: '0.875rem',
        color: tokens['--foreground'],
    },
    weekDays: {
        display: 'grid',
        gridTemplateColumns: 'repeat(7, 1fr)',
        gap: '2px',
        padding: '0 10px 11px',
    },
    weekDay: {
        display: 'grid',
        justifyItems: 'center',
        gap: '4px',
        padding: '4px 0',
        borderRadius: '6px',
        color: {
            default: tokens['--muted-foreground'],
            ':hover': tokens['--primary'],
        },
        fontSize: '10px',
        background: {
            default: null,
            ':hover': tokens['--sidebar-accent'],
        },
    },
    currentDay: {
        background: tokens['--sidebar-accent'],
        color: tokens['--primary'],
    },
    weekDate: {
        fontSize: '0.875rem',
        color: tokens['--foreground'],
    },
    weekDot: {
        borderRadius: '100%',
        width: '4px',
        height: '4px',
    },
    scheduledDot: {
        background: tokens['--primary'],
    },
    weekFooter: {
        display: 'flex',
        justifyContent: 'space-between',
        alignItems: 'center',
        minHeight: '41px',
        padding: '1px 8px 1px 15px',
        borderTop: `1px solid ${tokens['--sidebar-border']}`,
        color: tokens['--muted-foreground'],
        fontSize: '11px',
    },
    errors: {
        color: tokens['--priority-1'],
        marginBottom: '8px',
        fontSize: '0.875rem',
    },
    locationHint: {
        display: {
            default: null,
            '@media (max-width: 720px)': 'none',
        },
    },
    layoutButton: {
        paddingInline: {
            default: null,
            '@media (max-width: 410px)': '5px',
        },
    },
    layoutIcon: {
        display: {
            default: null,
            '@media (max-width: 410px)': 'none',
        },
    },
});
