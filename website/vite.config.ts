import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { type ComponentType, createElement } from 'react';
import { renderToString } from 'react-dom/server';
import { defineConfig, type Plugin, runnerImport } from 'vite';

const ROOT_TAG = '<div id="root">';

const prerender: Plugin = {
  name: 'prerender',
  apply: 'build',
  async transformIndexHtml(html, { path }) {
    if (path !== '/index.html') return;
    if (!html.includes(ROOT_TAG)) throw new Error(`index.html is missing ${ROOT_TAG}`);
    const { module } = await runnerImport<{ App: ComponentType }>('/src/App.tsx');
    return html.replace(ROOT_TAG, () => ROOT_TAG + renderToString(createElement(module.App)));
  },
};

export default defineConfig({
  plugins: [react(), tailwindcss(), prerender],
  build: { rolldownOptions: { input: ['index.html', '404.html'] } },
});
