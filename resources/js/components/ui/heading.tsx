'use client';

import type { StyleXComponentProps } from '@/../resources/js/lib/stylex';

import { useRender } from '@base-ui/react/use-render';
import { mergeStylexProps, stylexProps } from '@/../resources/js/lib/stylex';
import { tokens } from '@/../resources/js/styles/tokens.stylex';
import * as stylex from '@stylexjs/stylex';

const styles = stylex.create({
    root: {
        color: tokens['--foreground'],
        fontFamily: tokens['--font-heading'],
        fontSize: {
            default: '1.5rem',
            ':is(h1)': '2.25rem',
            ':is(h3)': '1.25rem',
            ':is(h4)': '1.125rem',
            ':is(h5)': '1rem',
            ':is(h6)': '0.875rem',
        },
        fontWeight: 400,
        lineHeight: 1.25,
        margin: 0,
        letterSpacing: '-0.02em',
    },
});

export type HeadingTag = 'h1' | 'h2' | 'h3' | 'h4' | 'h5' | 'h6';

export type HeadingProps = StyleXComponentProps<useRender.ComponentProps<'h2'>>;

export function Heading({ render, xstyle: consumerXstyle, className, ...restProps }: HeadingProps) {
    const props = restProps;
    const xstyle = consumerXstyle;

    return useRender({
        defaultTagName: 'h2',
        render,
        props: mergeStylexProps(
            {
                ...stylexProps(className, styles.root, xstyle),
                'data-slot': 'heading',
            },
            props,
        ),
    });
}
