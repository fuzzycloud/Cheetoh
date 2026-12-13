import { mkdir, readFile, writeFile, rm, copyFile, access } from 'node:fs/promises';
import path from 'node:path';
import { Marked } from 'marked';

// Only trusted, checked-in Markdown is rendered. Nothing runs in the browser.
const repository = 'https://github.com/fuzzycloud/Cheetoh';
const origin = 'https://fuzzycloud.github.io';
const base = '/Cheetoh/';
const output = 'site';
const pages = [
  ['docs/index.md', '', 'Overview', 'A small Rust blog built for speed. Explore Cheetoh, its architecture, and measured performance.'],
  ['README.md', 'getting-started', 'Get started', 'Run a small Rust blog with articles, comments, and protected author tools.'],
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
await mkdir(`${output}/images`, { recursive: true });
await copyFile('docs/images/cheetah-sprint.webp', `${output}/images/cheetah-sprint.webp`);
await copyFile('docs/performance-baseline.json', `${output}/performance-baseline.json`);

for (const [source, slug, title, description] of pages) {
  const home = slug === '';
  const headings = [];
  const ids = new Map();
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
        const stem = text.replace(/<[^>]*>/g, '').toLowerCase().replace(/[^a-z0-9\s-]/g, '').trim().replace(/\s+/g, '-');
        const count = ids.get(stem) ?? 0;
        ids.set(stem, count + 1);
        const id = count ? `${stem}-${count}` : stem;
        if (depth === 2) headings.push({ id, text });
        return `<h${depth} id="${id}">${text}</h${depth}>\n`;
      },
    },
  });
  const content = parser.parse(markdown);
  const navigation = pages.map(([file, , label]) => `<a href="${routes.get(file)}"${file === source ? ' aria-current="page"' : ''}>${label}</a>`).join('');
  const outline = headings.map(({ id, text }) => `<a href="#${id}">${text}</a>`).join('');
  const currentIndex = pages.findIndex(([file]) => file === source);
  const adjacent = [pages[currentIndex - 1], pages[currentIndex + 1]].map((page, index) => page
    ? `<a href="${routes.get(page[0])}"><span>${index ? 'Next page' : 'Previous page'}</span><strong>${page[2]}</strong></a>` : '<span></span>').join('');
  const html = `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>${escape(title)} · Cheetoh</title><meta name="description" content="${escape(description)}">
<link rel="canonical" href="${origin}${routes.get(source)}"><link rel="stylesheet" href="${base}styles.css">
</head><body class="${home ? 'home' : 'document'}"><a class="skip" href="#main">Skip to content</a>
<header class="site-header"><div class="header-inner"><a class="brand" href="${base}">Cheetoh<span class="brand-note">Built for speed.</span></a><div class="header-links"><a href="${base}getting-started/">Documentation</a><a href="${repository}" class="source-link">GitHub <span aria-hidden="true">↗</span></a></div></div></header>
${home ? `<main id="main" class="home-main">${content}</main>` : `<div class="docs-layout"><aside class="sidebar"><p class="nav-caption">Cheetoh docs</p><nav aria-label="Documentation">${navigation}</nav><a class="sidebar-note" href="${base}colophon/">A Rust experiment.<br>A nod to Rails.</a></aside><main id="main" class="article"><div class="page-context"><a href="${base}">Documentation</a><span aria-hidden="true">/</span><span>${title}</span></div><article>${content}</article><nav class="page-navigation" aria-label="Adjacent pages">${adjacent}</nav><a class="edit-link" href="${repository}/blob/main/${source}">Edit this page on GitHub</a></main><aside class="outline"><p class="nav-caption">On this page</p><nav aria-label="On this page">${outline}</nav></aside></div>`}
<footer class="site-footer"><div><a class="footer-brand" href="${base}">Cheetoh</a><p>A small blog. A complete experiment.</p></div><p>Made by <a href="https://fuzzycloud.in/">Fuzzy Cloud</a><br>and <a href="https://kunjan.in/">Kunjan Dalal</a>.</p><a href="${base}colophon/">The story behind it</a></footer>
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
