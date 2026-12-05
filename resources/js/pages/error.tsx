import * as stylex from '@stylexjs/stylex';

import { Box } from '@/components/ui/box';
import { Heading } from '@/components/ui/heading';
import { Stack } from '@/components/ui/stack';
import { Text } from '@/components/ui/text';

const styles = stylex.create({
    frame: {
        blockSize: '100dvh',
        inlineSize: 'calc(100% - 3rem)',
        marginInline: 'auto',
    },
    message: { marginBlock: 'auto', marginInline: 'auto' },
});

export function ErrorPage({ error }: { error: { status: number; message: string } }) {
    return (
        <Box render={<main />}>
            <Stack xstyle={styles.frame}>
                <Stack xstyle={styles.message}>
                    <Heading render={<h1 />}>{error.status}</Heading>
                    <Text tone="muted">{error.message}</Text>
                </Stack>
            </Stack>
        </Box>
    );
}
