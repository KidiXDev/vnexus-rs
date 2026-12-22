import { describe, expect, it } from 'vitest';

import { releaseNotes } from './release-notes';

const commit = (subject: string, index = 0) => ({
  hash: index.toString(16).padStart(40, '0'),
  subject
});
const link =
  '([`0000000`](https://github.com/KidiXDev/vnexus-rs/commit/0000000000000000000000000000000000000000))';

describe('release notes', () => {
  it('groups commits by prefix in a fixed section order', () => {
    const notes = releaseNotes(
      [
        commit('ci(release): pin actions'),
        commit('fix(steam): track a running game'),
        commit('initial commit'),
        commit('feat!: add a phone app'),
        commit('README: fix a typo')
      ],
      'v1.0.0',
      'v1.1.0'
    );
    expect(notes).toBe(
      [
        `## New Features\n\n- add a phone app ${link}`,
        `## Bug Fixes\n\n- **steam:** track a running game ${link}`,
        `## Maintenance\n\n- **release:** pin actions ${link}`,
        `## Other Changes\n\n- initial commit ${link}\n- README: fix a typo ${link}`,
        '**Full Changelog**: https://github.com/KidiXDev/vnexus-rs/compare/v1.0.0...v1.1.0'
      ].join('\n\n')
    );
  });

  it('lists the 50 newest commits and counts the rest', () => {
    const commits = Array.from({ length: 53 }, (_, index) =>
      commit(`fix: bug ${index}`, index)
    );
    const notes = releaseNotes(commits, 'v1.0.0', 'v1.1.0');
    expect(notes.match(/^- /gmu)).toHaveLength(50);
    expect(notes).toContain('- bug 49 ');
    expect(notes).not.toContain('- bug 50 ');
    expect(notes).toContain('(3 older commits not listed)');
  });
});
