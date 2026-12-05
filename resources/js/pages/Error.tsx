import * as stylex from '@stylexjs/stylex';
import { Heading } from '../components/ui/heading';
import { Text } from '../components/ui/text';
import { tokens } from '../styles/tokens.stylex';

const styles = stylex.create({
    main: {
        display: 'grid',
        minHeight: '100dvh',
        justifyContent: 'center',
        alignContent: 'center',
        gap: 12,
        padding: 24,
    },
    title: { fontWeight: 650 },
    message: { color: tokens['--muted-foreground'] },
});

export function ErrorPage({ error }: { error: { status: number; message: string } }) {
    return (
        <main {...stylex.props(styles.main)}>
            <Heading render={<h1 />} xstyle={styles.title}>
                {error.status}
            </Heading>
            <Text xstyle={styles.message}>{error.message}</Text>
        </main>
    );
}
