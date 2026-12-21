import { describe, expect, it } from 'vitest';

import { pairingLink, qrImage } from './remote-play';

const code = {
  pin: '482913',
  secondsLeft: 120,
  fingerprint: 'ab'.repeat(32),
  serverName: 'Living Room PC',
  port: 48010
};

describe('pairingLink', () => {
  it('encodes the address, port, fingerprint, pin and name', () => {
    expect(pairingLink(code, '192.168.1.20')).toBe(
      `vnexusplay://pair?h=192.168.1.20&p=48010&fp=${'ab'.repeat(32)}&pin=482913&n=Living%20Room%20PC`
    );
  });

  it('escapes reserved characters in the name', () => {
    expect(pairingLink({ ...code, serverName: 'A&B=C' }, '10.0.0.2')).toContain(
      '&n=A%26B%3DC'
    );
  });
});

describe('qrImage', () => {
  it('renders an svg data url', async () => {
    const image = await qrImage('vnexusplay://pair?h=1');
    expect(image.startsWith('data:image/svg+xml;charset=utf-8,')).toBe(true);
    expect(decodeURIComponent(image)).toContain('<svg');
  });
});
