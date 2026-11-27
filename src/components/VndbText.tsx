import { Fragment, type ReactNode } from 'react';

import { api } from '@/lib/api';

type TagName = 'b' | 'i' | 'u' | 's' | 'quote' | 'spoiler' | 'url';
interface TextNode {
  text: string;
}
interface TagNode {
  tag: TagName;
  argument?: string;
  children: Node[];
}
type Node = TextNode | TagNode;

const tagPattern = /\[(\/)?(b|i|u|s|quote|spoiler|url)(?:=([^\]]+))?\]/giu;

function parse(value: string): Node[] {
  const root: TagNode = { tag: 'quote', children: [] };
  const stack = [root];
  const current = () => stack.at(-1) ?? root;
  let cursor = 0;
  for (const match of value.matchAll(tagPattern)) {
    const index = match.index ?? 0;
    if (index > cursor)
      current().children.push({ text: value.slice(cursor, index) });
    const closing = Boolean(match[1]);
    const tag = match[2].toLowerCase() as TagName;
    if (!closing) {
      const node: TagNode = { tag, argument: match[3], children: [] };
      current().children.push(node);
      stack.push(node);
    } else if (stack.length > 1 && current().tag === tag) stack.pop();
    else current().children.push({ text: match[0] });
    cursor = index + match[0].length;
  }
  if (cursor < value.length)
    current().children.push({ text: value.slice(cursor) });
  return root.children;
}

function plain(nodes: Node[]): string {
  return nodes
    .map((node) => ('text' in node ? node.text : plain(node.children)))
    .join('');
}

export function plainVndbText(value: string) {
  return plain(parse(value));
}

function Spoiler({ children }: { children: ReactNode }) {
  return (
    <label className="cursor-pointer">
      <input
        type="checkbox"
        className="peer sr-only"
        aria-label="Reveal spoiler"
      />
      <span className="rounded-sm bg-foreground box-decoration-clone px-0.5 text-transparent transition-colors select-none peer-checked:bg-foreground/10 peer-checked:text-foreground peer-checked:select-text peer-focus-visible:outline-2 peer-focus-visible:outline-primary">
        {children}
      </span>
    </label>
  );
}

function render(
  nodes: Node[],
  onCharacter?: (id: string) => void
): ReactNode[] {
  return nodes.map((node, index) => {
    if ('text' in node) return <Fragment key={index}>{node.text}</Fragment>;
    const children = render(node.children, onCharacter);
    if (node.tag === 'b') return <strong key={index}>{children}</strong>;
    if (node.tag === 'i') return <em key={index}>{children}</em>;
    if (node.tag === 'u') return <u key={index}>{children}</u>;
    if (node.tag === 's') return <s key={index}>{children}</s>;
    if (node.tag === 'quote')
      return (
        <blockquote
          key={index}
          className="my-2 border-l-2 border-primary bg-primary/5 px-3 py-2"
        >
          {children}
        </blockquote>
      );
    if (node.tag === 'spoiler')
      return <Spoiler key={index}>{children}</Spoiler>;
    const destination = (node.argument ?? plain(node.children)).trim();
    const character = destination.match(/^\/?(c[1-9]\d*)$/iu)?.[1];
    if (character && onCharacter)
      return (
        <button
          key={index}
          className="inline bg-transparent p-0 text-primary underline underline-offset-2"
          onClick={() => onCharacter(character)}
        >
          {children}
        </button>
      );
    if (/^https:\/\//iu.test(destination))
      return (
        <button
          key={index}
          className="inline bg-transparent p-0 text-primary underline underline-offset-2"
          onClick={() => void api.openExternalUrl(destination)}
        >
          {children}
        </button>
      );
    return <Fragment key={index}>{children}</Fragment>;
  });
}

export function VndbText({
  children,
  onCharacter
}: {
  children: string;
  onCharacter?: (id: string) => void;
}) {
  return (
    <div className="whitespace-pre-wrap">
      {render(parse(children), onCharacter)}
    </div>
  );
}
