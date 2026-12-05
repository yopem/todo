import './styles/styles.css';
import '@fontsource-variable/geist';
import '../css/app.css';
import '../css/workspace.css';
import { createInertiaApp, router } from '@inertiajs/react';
import * as stylex from '@stylexjs/stylex';
import { lightTheme, rootStyles, themeMarker } from './styles/tokens.stylex';
import ErrorPage from './pages/Error';
import { Workspace } from './pages/Workspace';

if (typeof document !== 'undefined') {
    const { className } = stylex.props(themeMarker, lightTheme, rootStyles.html);
    document.documentElement.classList.add(...(className ?? '').split(' ').filter(Boolean));
    document.documentElement.dataset.theme = 'light';
}

void createInertiaApp({
    resolve(name) {
        if (name === 'Workspace') return Workspace;
        if (name === 'Error') return ErrorPage;
        throw new Error(`Unknown Inertia page: ${name}`);
    },
    serverHead: true,
    progress: {
        color: '#4b42bd',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
