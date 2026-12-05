import * as stylex from '@stylexjs/stylex';
import { tokens } from '../styles/tokens.stylex';

export const styles = stylex.create({
    accent: (color: string) => ({ color }),
    control: {
        cursor: 'pointer',
        outline: { default: null, ':focus-visible': `2px solid ${tokens['--ring']}` },
        outlineOffset: 2,
    },

    root: {
        position: {
            default: 'sticky',
            '@media (max-width: 720px)': 'fixed',
        },
        top: 0,
        maxHeight: '100dvh',
        minHeight: '100dvh',
        overflowY: 'auto',
        padding: '25px 17px 16px',
        background: tokens['--sidebar'],
        borderRight: `1px solid ${tokens['--sidebar-border']}`,
        display: {
            default: 'flex',
            '@media (max-width: 720px)': 'none',
        },
        flexDirection: 'column',
        inset: {
            default: null,
            '@media (max-width: 720px)': '0 auto 0 0',
        },
        width: {
            default: null,
            '@media (max-width: 720px)': 'min(280px, 90vw)',
        },
        zIndex: {
            default: null,
            '@media (max-width: 720px)': 8,
        },
    },
    brand: {
        display: 'flex',
        alignItems: 'center',
        gap: '11px',
        padding: '0 7px',
    },
    brandName: {
        display: 'block',
        fontSize: '17px',
        letterSpacing: '-0.04em',
        fontWeight: 700,
        lineHeight: '1.2',
    },
    brandSubtitle: {
        display: 'block',
        color: tokens['--muted-foreground'],
        fontSize: '11px',
        lineHeight: '1.5',
    },
    logo: {
        width: '36px',
        height: '36px',
        borderRadius: '10px',
        background: tokens['--primary'],
        display: 'grid',
        alignContent: 'center',
        justifyItems: 'center',
        gap: '3px',
    },
    logoStroke: {
        background: tokens['--background'],
        borderRadius: '2px',
        width: '16px',
        height: '2px',
        transform: 'rotate(-22deg)',
    },
    logoMiddle: {
        width: '12px',
    },
    logoBottom: {
        width: '8px',
    },
    topActions: {
        display: 'grid',
        gap: '9px',
        margin: '27px 2px 14px',
    },
    addTask: {
        justifyContent: 'center',
    },
    search: {
        display: 'flex',
        alignItems: 'center',
        gap: '10px',
        width: '100%',
        padding: '8px 10px',
        borderRadius: '7px',
        fontSize: '13px',
        color: tokens['--muted-foreground'],
        textAlign: 'left',
        minHeight: '36px',
        border: `1px solid ${tokens['--sidebar-border']}`,
        background: {
            default: tokens['--background'],
            ':hover': tokens['--workspace-hover'],
        },
    },
    item: {
        display: 'flex',
        alignItems: 'center',
        gap: '10px',
        width: '100%',
        padding: '8px 10px',
        borderRadius: '7px',
        fontSize: '13px',
        color: tokens['--workspace-text'],
        textAlign: 'left',
        minHeight: '36px',
        background: {
            default: null,
            ':hover': tokens['--workspace-hover'],
        },
    },
    active: {
        background: tokens['--sidebar-accent'],
        color: tokens['--sidebar-accent-foreground'],
        fontWeight: 620,
    },
    itemIcon: {
        flexShrink: 0,
    },
    itemName: {
        flex: '1',
        overflow: 'hidden',
        textOverflow: 'ellipsis',
        whiteSpace: 'nowrap',
    },
    count: {
        fontVariantNumeric: 'tabular-nums',
        fontSize: '11px',
    },
    items: {
        display: 'grid',
        gap: '2px',
    },
    section: {
        marginTop: '20px',
    },
    sectionHeader: {
        minHeight: '31px',
        paddingLeft: '9px',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'space-between',
        color: tokens['--muted-foreground'],
    },
    sectionHeading: {
        fontSize: '11px',
        fontWeight: 680,
        textTransform: 'uppercase',
        letterSpacing: '0.065em',
    },
    placeholder: {
        color: tokens['--muted-foreground'],
    },
    local: {
        marginTop: 'auto',
        padding: '28px 9px 0',
        fontSize: '11px',
        color: tokens['--muted-foreground'],
        display: 'flex',
        alignItems: 'center',
        gap: '8px',
    },
    online: {
        height: '7px',
        width: '7px',
        borderRadius: '100%',
        background: tokens['--success'],
    },
    mobileClose: {
        display: {
            default: 'none',
            '@media (max-width: 720px)': 'block',
        },
        marginLeft: {
            default: null,
            '@media (max-width: 720px)': 'auto',
        },
    },
    scrim: {
        display: {
            default: 'none',
            '@media (max-width: 720px)': 'block',
        },
        zIndex: {
            default: null,
            '@media (max-width: 720px)': 7,
        },
        position: {
            default: null,
            '@media (max-width: 720px)': 'fixed',
        },
        inset: {
            default: null,
            '@media (max-width: 720px)': 0,
        },
        background: {
            default: null,
            '@media (max-width: 720px)': tokens['--overlay-backdrop'],
        },
    },
    openClose: {
        display: 'block',
        marginLeft: 'auto',
    },
    open: {
        display: {
            default: null,
            '@media (max-width: 720px)': 'flex',
        },
    },
});
