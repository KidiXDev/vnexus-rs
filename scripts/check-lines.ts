import { readdirSync, readFileSync } from 'node:fs';
import { extname, join } from 'node:path';

const roots = ['src', 'src-tauri/src'];
const extensions = new Set(['.ts', '.tsx', '.rs']);
const violations: string[] = [];

function visit(directory: string): void {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) {
      visit(path);
    } else if (extensions.has(extname(entry.name))) {
      const lines = readFileSync(path, 'utf8').split(/\r?\n/u).length;
      if (lines > 800) violations.push(`${path}: ${lines} lines`);
    }
  }
}

roots.forEach((root) => visit(root));

if (violations.length > 0) {
  console.error(`Files exceed the 800-line limit:\n${violations.join('\n')}`);
  process.exit(1);
}

console.log('All authored TypeScript and Rust files are within 800 lines.');
