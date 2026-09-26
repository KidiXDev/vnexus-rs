export const loadGameDetailPage = () => import('@/pages/detail/GameDetailPage');
export const loadGameEditorPage = () => import('@/pages/editor/GameEditorPage');
export const loadSettingsPage = () => import('@/pages/settings/SettingsPage');
export const loadStatisticsPage = () =>
  import('@/pages/statistics/StatisticsPage');
export const loadTranslatorPage = () =>
  import('@/pages/translator/TranslatorPage');

export function preloadRoute(pathname: string) {
  if (pathname === '/settings') return loadSettingsPage();
  if (pathname === '/stats') return loadStatisticsPage();
  if (pathname === '/translator') return loadTranslatorPage();
  if (pathname === '/add' || pathname.endsWith('/edit'))
    return loadGameEditorPage();
  if (pathname.startsWith('/game/')) return loadGameDetailPage();
  return Promise.resolve();
}
