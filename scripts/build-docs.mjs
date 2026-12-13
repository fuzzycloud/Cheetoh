import { mkdir, readFile, writeFile, rm, copyFile, access } from 'node:fs/promises';
import path from 'node:path';
import { Marked } from 'marked';

// Only trusted, checked-in Markdown is rendered. Nothing runs in the browser.
const repository = 'https://github.com/fuzzycloud/Cheetoh';
const origin = 'https://fuzzycloud.github.io';
const base = '/Cheetoh/';
const output = 'site';
const pages = [
  ['README.md', '', 'Get started', 'Run a small Rust blog with articles, comments, and protected author tools.'],
  ['docs/architecture.md', 'architecture', 'Architecture', 'How the application is organized and checked.'],
  ['docs/product.md', 'product', 'Scope', 'The purpose and boundaries of this experimental blog.'],
  ['docs/performance.md', 'performance', 'Performance', 'Measured latency, throughput, memory, and the limits of the benchmark.'],
  ['docs/decisions.md', 'decisions', 'Decisions', 'The reasoning behind the implementation.'],
  ['docs/github-actions.md', 'github-actions', 'GitHub Actions', 'Application checks and documentation publishing.'],
  ['docs/colophon.md', 'colophon', 'Colophon', 'The people and choices behind Cheetoh.'],
];
const routes = new Map(pages.map(([source, slug]) => [source, `${base}${slug ? `${slug}/` : ''}`]));
const escape = (text) => text.replaceAll('&', '&amp;').replaceAll('"', '&quot;').replaceAll('<', '&lt;').replaceAll('>', '&gt;');
await rm(output, { recursive: true, force: true });
await mkdir(output, { recursive: true });
await copyFile('docs/site.css', `${output}/styles.css`);
await copyFile('docs/performance-baseline.json', `${output}/performance-baseline.json`);

for (const [source, slug, title, description] of pages) {
  const markdown = (await readFile(source, 'utf8')).replace(/^---\r?\n[\s\S]*?\r?\n---\r?\n/, '');
  const parser = new Marked({
    walkTokens(token) {
      if (token.type !== 'link' && token.type !== 'image') return;
      if (/^(?:[a-z][a-z\d+.-]*:|\/\/|#)/i.test(token.href)) return;
      const [file, fragment] = token.href.split('#');
      const resolved = path.posix.normalize(path.posix.join(path.posix.dirname(source), file));
      token.href = (routes.get(resolved) ?? (resolved === 'docs/performance-baseline.json'
        ? `${base}performance-baseline.json` : `${repository}/blob/main/${resolved}`)) + (fragment ? `#${fragment}` : '');
    },
    renderer: {
      heading({ tokens, depth }) {
        const text = this.parser.parseInline(tokens);
        const id = text.replace(/<[^>]*>/g, '').toLowerCase().replace(/[^a-z0-9\s-]/g, '').trim().replace(/\s+/g, '-');
        return `<h${depth} id="${id}">${text}</h${depth}>\n`;
      },
    },
  });
  const navigation = pages.map(([file, , label]) => `<a href="${routes.get(file)}"${file === source ? ' aria-current="page"' : ''}>${label}</a>`).join('');
  const html = `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>${escape(title)} · Cheetoh</title><meta name="description" content="${escape(description)}">
<link rel="canonical" href="${origin}${routes.get(source)}"><link rel="stylesheet" href="${base}styles.css">
</head><body><a class="skip" href="#main">Skip to content</a>
<header><a class="brand" href="${base}">Cheetoh<span>A small Rust blog</span></a><a href="${repository}">Source on GitHub ↗</a></header>
<div class="layout"><nav aria-label="Documentation">${navigation}</nav><main id="main">${parser.parse(markdown)}</main></div>
<footer>Made by <a href="https://fuzzycloud.in/">Fuzzy Cloud</a> and <a href="https://kunjan.in/">Kunjan Dalal</a>. <a href="${repository}/blob/main/${source}">Edit this page</a></footer>
</body></html>`;
  const directory = path.join(output, slug);
  await mkdir(directory, { recursive: true });
  await writeFile(path.join(directory, 'index.html'), html);
}
await writeFile(`${output}/.nojekyll`, '');

// Check the published paths and fragment targets, including the project prefix.
for (const [, slug] of pages) {
  const html = await readFile(path.join(output, slug, 'index.html'), 'utf8');
  for (const [, url] of html.matchAll(/(?:href|src)="([^"]+)"/g)) {
    if (!url.startsWith(base) && !url.startsWith('#')) continue;
    const [pathname, fragment] = url.split('#');
    const target = pathname ? path.join(output, pathname.slice(base.length), pathname.endsWith('/') ? 'index.html' : '') : path.join(output, slug, 'index.html');
    await access(target);
    if (fragment && !(await readFile(target, 'utf8')).includes(`id="${fragment}"`)) {
      throw new Error(`Missing anchor: ${url}`);
    }
  }
}
console.log(`Built and checked ${pages.length} documentation pages in ${output}/`);
