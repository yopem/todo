'use client';

import type { StyleXComponentProps } from '@/../resources/js/lib/stylex';
import type { ComponentPropsWithoutRef, RefAttributes } from 'react';

import { mergeStylexProps, stylexProps } from '@/../resources/js/lib/stylex';
import { tokens } from '@/../resources/js/styles/tokens.stylex';
import * as stylex from '@stylexjs/stylex';

const styles = stylex.create({
    root: {
        inlineSize: '100%',
        marginInline: 'auto',
        maxInlineSize: '90rem',
        paddingInline: `calc(${tokens['--spacing']} * 4)`,
    },
    fluid: { maxInlineSize: 'none' },
});

type ContainerElementProps = ComponentPropsWithoutRef<'div'> & RefAttributes<HTMLDivElement>;

export type ContainerProps = StyleXComponentProps<ContainerElementProps, { fluid?: boolean }>;

export function Container({ fluid = false, xstyle, className, ref, ...props }: ContainerProps) {
    return (
        <div
            data-slot="container"
            {...mergeStylexProps(stylexProps(className, styles.root, fluid && styles.fluid, xstyle), props)}
            ref={ref}
        />
    );
}
