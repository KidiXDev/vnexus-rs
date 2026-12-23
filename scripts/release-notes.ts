import { execFileSync } from 'node:child_process';

const REPOSITORY = 'https://github.com/KidiXDev/vnexus-rs';
const MAX_COMMITS = 50;
const OTHER = 'Other Changes';
const SECTIONS: Record<string, string[]> = {
  'New Features': ['feat'],
  'Bug Fixes': ['fix'],
  Performance: ['perf'],
  Refactoring: ['refactor'],
  Documentation: ['docs'],
  Maintenance: ['build', 'ci', 'chore', 'style', 'test', 'revert'],
  [OTHER]: []
};

export interface Commit {
  hash: string;
  subject: string;
}

function categorize({ hash, subject }: Commit) {
  const match = /^(\w+)(?:\(([^)]+)\))?!?:\s*(.+)$/u.exec(subject);
  const section = Object.keys(SECTIONS).find((title) =>
    SECTIONS[title].includes(match?.[1].toLowerCase() ?? '')
  );
  const scope = match?.[2] ? `**${match[2]}:** ` : '';
  const text = section && match ? `${scope}${match[3]}` : subject;
  const link = `[\`${hash.slice(0, 7)}\`](${REPOSITORY}/commit/${hash})`;
  return { section: section ?? OTHER, line: `- ${text} (${link})` };
}

export function releaseNotes(
  commits: Commit[],
  previousTag: string,
  tag: string
): string {
  const entries = commits
    .slice(0, MAX_COMMITS)
    .map((commit) => categorize(commit));
  const sections = Object.keys(SECTIONS).flatMap((title) => {
    const lines = entries
      .filter((entry) => entry.section === title)
      .map((entry) => entry.line);
    return lines.length > 0 ? [`## ${title}\n\n${lines.join('\n')}`] : [];
  });
  const hidden = commits.length - entries.length;
  const more = hidden > 0 ? ` (${hidden} older commits not listed)` : '';
  const changelog = `**Full Changelog**: ${REPOSITORY}/compare/${previousTag}...${tag}${more}`;
  return [...sections, changelog].join('\n\n');
}

function git(...args: string[]): string {
  return execFileSync('git', args, { encoding: 'utf8' }).trim();
}

if (import.meta.main) {
  const tag = process.argv[2];
  if (!tag) throw new Error('Usage: bun scripts/release-notes.ts <tag>');
  const previousTag = git(
    'describe',
    '--tags',
    '--abbrev=0',
    '--match=v*',
    '--exclude=*-*',
    `${tag}^`
  );
  const commits = git(
    'log',
    '--no-merges',
    '--format=%H %s',
    `${previousTag}..${tag}`
  )
    .split('\n')
    .filter(Boolean)
    .map((line) => ({ hash: line.slice(0, 40), subject: line.slice(41) }));
  console.log(releaseNotes(commits, previousTag, tag));
}
