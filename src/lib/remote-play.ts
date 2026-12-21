import QRCode from 'qrcode';

import type { PairingCode } from '@/types/models';

export function pairingLink(code: PairingCode, address: string): string {
  const params: Array<[string, string]> = [
    ['h', address],
    ['p', String(code.port)],
    ['fp', code.fingerprint],
    ['pin', code.pin],
    ['n', code.serverName]
  ];
  const query = params
    .map(([key, value]) => `${key}=${encodeURIComponent(value)}`)
    .join('&');
  return `vnexusplay://pair?${query}`;
}

export async function qrImage(text: string): Promise<string> {
  const svg = await QRCode.toString(text, {
    type: 'svg',
    errorCorrectionLevel: 'M',
    margin: 2
  });
  return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
}
