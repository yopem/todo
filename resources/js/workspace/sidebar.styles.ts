import * as stylex from '@stylexjs/stylex';
import { themeMarker, tokens } from '../styles/tokens.stylex';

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
        padding: `calc(${tokens['--spacing']} * 4)`,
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
        gap: `calc(${tokens['--spacing']} * 2)`,
    },
    brandName: {
        display: 'block',
        fontSize: '16px',
        letterSpacing: '-0.02em',
        fontWeight: 500,
        lineHeight: '1.2',
    },
    logo: {
        flexShrink: 0,
        filter: {
            default: 'none',
            [stylex.when.ancestor('[data-theme="dark"]', themeMarker)]: 'invert(1)',
        },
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
        justifyContent: 'flex-start',
    },
    item: {
        inlineSize: '100%',
        justifyContent: 'flex-start',
        textAlign: 'start',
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
