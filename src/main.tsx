import React from 'react';
import ReactDOM from 'react-dom/client';
import App from '@/App';
import 'sonner/dist/styles.css';
import '@/index.css';

document.documentElement.classList.add('dark');

ReactDOM.createRoot(document.querySelector('#root') as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>
);
