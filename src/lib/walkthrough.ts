export function isSeiyaWalkthrough(value: string): boolean {
  try {
    const url = new URL(value);
    const onSite =
      url.hostname === 'seiya-saiga.com' ||
      url.hostname.endsWith('.seiya-saiga.com');
    return (
      (url.protocol === 'https:' || url.protocol === 'http:') &&
      onSite &&
      url.pathname.startsWith('/game/') &&
      url.pathname.endsWith('.html') &&
      url.pathname.split('/').filter(Boolean).length >= 3
    );
  } catch {
    return false;
  }
}
