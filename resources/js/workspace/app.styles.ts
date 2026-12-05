import * as stylex from '@stylexjs/stylex';
import { tokens } from '../styles/tokens.stylex';

export const styles = stylex.create({
    accent: (color: string) => ({ color }),

    control: {
        cursor: 'pointer',
        outline: {
            default: null,
            ':focus-visible': `2px solid ${tokens['--primary']}`,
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
        fontSize: '13px',
    },
    tools: {
        display: 'flex',
        alignItems: 'center',
        gap: '9px',
        minWidth: 0,
    },
    locationName: {
        color: tokens['--foreground'],
        fontWeight: 580,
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
        maxWidth: '1260px',
        marginInline: 'auto',
        padding: {
            default: '43px clamp(24px, 4.2vw, 68px) 56px',
            '@media (max-width: 720px)': '24px 16px 36px',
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
        margin: 0,
        fontWeight: 660,
        fontSize: 'clamp(30px, 4.4vw, 42px)',
        lineHeight: '1.12',
        letterSpacing: '-0.05em',
        overflowWrap: 'anywhere',
    },
    titleIcon: {
        flexShrink: 0,
    },
    subtitle: {
        marginTop: '7px',
        color: tokens['--muted-foreground'],
        fontSize: '14px',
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
        fontSize: '13px',
    },
    summaryRow: {
        display: 'flex',
        alignItems: 'center',
        gap: '8px',
    },
    summaryTitle: {
        color: tokens['--workspace-text'],
        fontWeight: 590,
    },
    week: {
        border: `1px solid ${tokens['--sidebar-border']}`,
        background: tokens['--sidebar'],
        borderRadius: '12px',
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
        fontSize: '13px',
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
        fontSize: '13px',
        fontWeight: 650,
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
        fontSize: '13px',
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
