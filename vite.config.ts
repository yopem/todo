import babel from '@rolldown/plugin-babel';
import { createRequire as yopemCreateRequire } from 'node:module';
import { fileURLToPath as yopemFileURLToPath } from 'node:url';
import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import { wgslVitePlugin } from '@vgpu/wgsl/loader-vite';
import react from '@vitejs/plugin-react';
import laravel from 'laravel-vite-plugin';
import { defineConfig } from 'vite-plus';

const yopemSource = yopemFileURLToPath(new URL('./src', import.meta.url));
const yopemBabelPlugins = [
    [
        '@stylexjs/babel-plugin',
        {
            aliases: { '@/*': [yopemSource + '/*'] },
            dev: process.env.NODE_ENV !== 'production',
            runtimeInjection: false,
            treeshakeCompensation: true,
            unstable_moduleResolution: { type: 'commonJS' },
        },
    ],
];
const yopemPostcssPlugin = yopemCreateRequire(import.meta.url)('@stylexjs/postcss-plugin')({
    cwd: yopemFileURLToPath(new URL('.', import.meta.url)),
    include: ['resources/js/**/*.{js,jsx,ts,tsx}'],
    babelConfig: {
        babelrc: false,
        parserOpts: { plugins: ['typescript', 'jsx'] },
        plugins: yopemBabelPlugins,
    },
    useCSSLayers: true,
});
if (typeof yopemPostcssPlugin?.postcssPlugin !== 'string') throw new Error('Invalid StyleX PostCSS plugin');

export default defineConfig({
    lint: {
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'resources/views/**'],
    },
    plugins: [
        babel({ plugins: yopemBabelPlugins }),

        laravel({
            input: 'resources/js/app.tsx',
            refresh: ['resources/views/**'],
            // The Rust server uses HTTP by default.
            detectTls: false,
        }),
        inertia(),
        react(),
        tailwindcss(),
        wgslVitePlugin(),
    ],
    server: {
        host: 'localhost',
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },

    resolve: { alias: { '@': yopemSource } },
    css: { postcss: { plugins: [yopemPostcssPlugin] } },
});
