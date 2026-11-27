import React from 'react';
import ReactDOM from 'react-dom/client';

import App from '@/App';
import { installErrorLogging } from '@/lib/log';

import 'sonner/dist/styles.css';
import '@/index.css';

installErrorLogging();
document.documentElement.classList.add('dark');

const nativeContextMenu =
  import.meta.env.DEV || import.meta.env.TAURI_ENV_DEBUG === 'true';

if (!nativeContextMenu)
  document.addEventListener('contextmenu', (event) => {
    const target = event.target as HTMLElement | null;
    if (!target?.closest('input, textarea, [contenteditable="true"]'))
      event.preventDefault();
  });

ReactDOM.createRoot(document.querySelector('#root') as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>
);
