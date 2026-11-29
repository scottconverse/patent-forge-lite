#!/usr/bin/env node
// Renders every mermaid diagram in the named files and fails if any of them does not parse.
//
// This is a local tool, not a CI step: it needs a mermaid build and a Playwright install, and
// neither is vendored in this repository. Point it at them:
//
//   $env:MERMAID_BUNDLE    = "<...>/node_modules/mermaid/dist/mermaid.min.js"
//   $env:PLAYWRIGHT_MODULE = "<...>/node_modules/playwright"     # optional when resolvable
//   node scripts/render-mermaid.cjs README.md docs/ARCHITECTURE.md docs/USER-MANUAL.md docs/index.html
//
// Extraction is by file type: ```mermaid fences in Markdown, <pre class="mermaid"> blocks in HTML.
// A named file that yields no diagrams is an error, because a silent pass is how a count stops
// meaning anything.
//
// --write-manual-figures writes ONLY figures/manual-01.svg ... manual-06.svg beside USER-MANUAL.md.
// --check-manual-figures rerenders and byte-compares without writing; use the same tool versions.
// --check-figure-sources needs no browser/dependencies: checks links, source hashes and SVG safety.
// --list prints the inventory. --self-test runs dependency-free extraction/safety regressions.
// The site uses its own CDN copy; a local render is not deployed-page or GPUI acceptance.
const fs = require('fs');
const path = require('path');
const crypto = require('crypto');
const assert = require('node:assert/strict');

function fail(message) {
  console.error(`render-mermaid: ${message}`);
  process.exit(2);
}

function playwright() {
  const located = process.env.PLAYWRIGHT_MODULE;
  if (located) {
    try {
      return require(located);
    } catch (error) {
      fail(`cannot load Playwright from PLAYWRIGHT_MODULE=${located}: ${error.message}`);
    }
  }
  try {
    return require('playwright');
  } catch {
    fail('Playwright not found; set PLAYWRIGHT_MODULE to a directory containing node_modules/playwright');
  }
}

function mermaidBundle() {
  const bundle = process.env.MERMAID_BUNDLE;
  if (!bundle) fail('set MERMAID_BUNDLE to mermaid/dist/mermaid.min.js');
  if (!fs.existsSync(bundle)) fail(`MERMAID_BUNDLE does not exist: ${bundle}`);
  return bundle;
}

const NAMED_ENTITIES = { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'", nbsp: ' ' };

// HTML entities are decoded because a diagram written in a page may use them for < and >.
function decodeEntities(text) {
  return text.replace(/&(#[xX]?[0-9a-fA-F]+|[a-zA-Z]+);/g, (whole, name) => {
    if (name[0] === '#') {
      const hex = name[1] === 'x' || name[1] === 'X';
      const code = parseInt(name.slice(hex ? 2 : 1), hex ? 16 : 10);
      return Number.isFinite(code) ? String.fromCodePoint(code) : whole;
    }
    return NAMED_ENTITIES[name] ?? whole;
  });
}

function extractBlocks(text, extension) {
  const blocks = [];
  let match;
  if (extension === '.md' || extension === '.markdown') {
    const fenced = /^[ \t]*(`{3,}|~{3,})[ \t]*mermaid[ \t]*\r?\n([\s\S]*?)^[ \t]*\1[ \t]*$/gmi;
    while ((match = fenced.exec(text)) !== null) blocks.push(match[2]);
    return blocks;
  }
  if (extension === '.html' || extension === '.htm') {
    const container = /<(pre|div)\b[^>]*\bclass\s*=\s*["'][^"']*\bmermaid\b[^"']*["'][^>]*>([\s\S]*?)<\/\1\s*>/gi;
    while ((match = container.exec(text)) !== null) blocks.push(decodeEntities(match[2]));
    const script = /<script\b[^>]*\btype\s*=\s*["'](?:text|application)\/mermaid["'][^>]*>([\s\S]*?)<\/script\s*>/gi;
    while ((match = script.exec(text)) !== null) blocks.push(decodeEntities(match[1]));
    return blocks;
  }
  throw new Error(`expected .md or .html, got ${extension}`);
}

const canonical = (source) => source.replace(/\r\n?/g, '\n').trim() + '\n';
const digest = (source) => crypto.createHash('sha256').update(canonical(source), 'utf8').digest('hex');
const figureName = (index) => `manual-${String(index).padStart(2, '0')}.svg`;
const manualTitles = [
  'First analysis: install, create a synthetic project, run feasibility, read and export',
  'Setup: replay, on-machine model, or authorized synthetic Cloud API',
  'CLI and HTTP API: distinct capabilities using the shared service',
  'Components: service, conditional pre-launch research, runner, providers and SQLite',
  'Lifecycle: authorize, optionally research, create run, checkpoint workflow stages',
  'Storage: runs, per-run event sequences, composite event key and revision lineage',
];

function renderConfig(hash) {
  return {
    startOnLoad: false, theme: 'neutral', look: 'classic', securityLevel: 'strict',
    deterministicIds: true, deterministicIDSeed: hash,
    // ER table strokes also use Mermaid's rough-shape seed in the classic look.
    handDrawnSeed: parseInt(hash.slice(0, 8), 16) || 1,
    fontFamily: 'Arial', fontSize: 16, htmlLabels: false,
    flowchart: { htmlLabels: false, useMaxWidth: false },
    sequence: { useMaxWidth: false }, er: { useMaxWidth: false },
  };
}

function svgSafetyIssue(svg) {
  if (!/<svg\b/i.test(svg) || !/<\/svg>\s*$/i.test(svg)) return 'not a complete SVG';
  if (/<\s*(script|foreignObject|iframe|object|embed|image|use|link|a)\b/i.test(svg)) return 'active or external element';
  if (/<!DOCTYPE|<!ENTITY|<\?xml-stylesheet|\son[a-z]+\s*=/i.test(svg)) return 'active markup or entity';
  // Generated figures need no resource other than internal marker references.
  const links = svg.matchAll(/\b(?:[\w.-]+:)?(?:href|src)\s*=\s*["']([^"']*)["']/gi);
  for (const match of links) if (!match[1].startsWith('#')) return 'external resource';
  if (/@import|expression\s*\(|javascript\s*:/i.test(svg)) return 'active stylesheet';
  for (const match of svg.matchAll(/url\s*\(([^)]*)\)/gi)) {
    if (!match[1].trim().replace(/^["']|["']$/g, '').startsWith('#')) return 'external stylesheet resource';
  }
  return null;
}

function selfTest() {
  assert.deepEqual(extractBlocks('```mermaid\nflowchart LR\n A-->B\n```\n', '.md'), ['flowchart LR\n A-->B\n']);
  assert.equal(extractBlocks('~~~mermaid\r\nflowchart TD\r\n A-->B\r\n~~~\r\n', '.md').length, 1);
  assert.equal(extractBlocks('<pre class="mermaid">A--&gt;B</pre><div class=\'x mermaid\'>C--&gt;D</div>', '.html').length, 2);
  assert.equal(extractBlocks('<script type="text/mermaid">A--&gt;B</script>', '.html').length, 1);
  assert.equal(extractBlocks('No diagrams.', '.md').length, 0);
  assert.equal(digest('  A\r\nB \r\n'), digest('A\nB\n'));
  assert.deepEqual(renderConfig(digest('A\r\n')), renderConfig(digest('A\n')));
  assert.equal(renderConfig('00000000').handDrawnSeed, 1); // Mermaid's zero means random.
  assert.equal(renderConfig('12345678').handDrawnSeed, 0x12345678);
  assert.equal(renderConfig('12345678').deterministicIDSeed, '12345678');
  assert.equal(svgSafetyIssue('<svg><path marker-end="url(#arrow)"/></svg>'), null);
  for (const bad of [
    '<svg><script>alert(1)</script></svg>', '<svg onload="bad()"></svg>',
    '<svg><image href="https://example.invalid/x"/></svg>',
    '<svg><style>@import "x";</style></svg>', '<svg><path style="fill:url(data:image/x)"/></svg>',
    '<svg><foreignObject/></svg>', '<!DOCTYPE svg><svg></svg>', '<svg><a href="#x"/></svg>',
  ]) assert.notEqual(svgSafetyIssue(bad), null, bad);
  console.log('render-mermaid: extraction, canonical hash, render seeds and SVG safety self-tests passed');
}

function manualWork(work) {
  const manual = work.filter((item) => path.basename(item.file) === 'USER-MANUAL.md');
  if (manual.length !== 6) throw new Error(`expected exactly 6 manual diagrams, found ${manual.length}`);
  if (new Set(manual.map((item) => item.file)).size !== 1) throw new Error('multiple manuals are ambiguous');
  const body = fs.readFileSync(manual[0].file, 'utf8');
  for (const item of manual) {
    const name = figureName(item.index);
    if (!new RegExp(`!\\[[^\\]\\r\\n]+\\]\\(figures/${name.replace('.', '\\.')}\\)`).test(body)) {
      throw new Error(`missing local figure embed/alt text for ${name}`);
    }
  }
  return manual;
}

function checkFigureSources(work) {
  for (const item of manualWork(work)) {
    const file = path.join(path.dirname(item.file), 'figures', figureName(item.index));
    const svg = fs.readFileSync(file, 'utf8');
    if (!svg.includes(`data-mermaid-source-sha256="${digest(item.src)}"`)) throw new Error(`stale Mermaid source: ${file}`);
    const unsafe = svgSafetyIssue(svg);
    if (unsafe) throw new Error(`${file}: ${unsafe}`);
  }
  console.log('render-mermaid: 6/6 offline figure sources, links and safety strings checked (no render)');
}

async function main(args = process.argv.slice(2)) {
  const options = new Set(args.filter((arg) => arg.startsWith('--')));
  const allowed = ['--self-test', '--list', '--write-manual-figures', '--check-manual-figures', '--check-figure-sources'];
  for (const option of options) if (!allowed.includes(option)) throw new Error(`unknown option ${option}`);
  if (options.has('--self-test')) { selfTest(); return; }
  if (options.has('--write-manual-figures') && options.has('--check-manual-figures')) throw new Error('choose write or check, not both');
  let files = args.filter((arg) => !arg.startsWith('--')).map((file) => path.resolve(file));
  if (!files.length && options.has('--check-figure-sources')) files = [path.resolve(__dirname, '../docs/USER-MANUAL.md')];
  if (!files.length) throw new Error('name at least one Markdown or HTML file');

  const work = [];
  const inventory = [];
  for (const file of files) {
    const blocks = extractBlocks(fs.readFileSync(file, 'utf8'), path.extname(file).toLowerCase());
    if (!blocks.length) throw new Error(`EMPTY ${file}: no diagrams found; not a pass`);
    inventory.push({ file, diagrams: blocks.length });
    blocks.forEach((src, index) => work.push({ file, index: index + 1, src: canonical(src) }));
  }
  if (options.has('--list')) { console.log(JSON.stringify({ files: inventory, diagrams: work.length }, null, 2)); return; }
  if (options.has('--check-figure-sources')) { checkFigureSources(work); return; }
  const wantsFigures = options.has('--write-manual-figures') || options.has('--check-manual-figures');
  if (wantsFigures) manualWork(work);
  const { chromium } = playwright();
  const bundle = mermaidBundle();
  const browser = await chromium.launch({
    headless: true,
    args: ['--no-sandbox', '--disable-background-networking'],
    executablePath: process.env.CHROME_PATH || undefined,
  });
  let failed = 0;
  const rendered = [];
  let requests = 0;
  try {
    const context = await browser.newContext({ viewport: { width: 1600, height: 1200 }, reducedMotion: 'reduce' });
    await context.route('**/*', (route) => { requests++; return route.abort(); });
    for (const item of work) {
      // Isolating each document prevents Mermaid's counters from depending on target order.
      const page = await context.newPage();
      try {
        await page.setContent('<!doctype html><html><body></body></html>');
        await page.addScriptTag({ path: bundle });
        const hash = digest(item.src);
        const title = path.basename(item.file) === 'USER-MANUAL.md' ? manualTitles[item.index - 1] : `Architecture diagram ${item.index}`;
        const result = await page.evaluate(async ({ src, hash, title, config }) => {
          mermaid.initialize(config);
          await document.fonts.ready;
          await mermaid.parse(src);
          const id = `pfl-${hash.slice(0, 16)}`;
          const { svg } = await mermaid.render(id, src);
          const xml = new DOMParser().parseFromString(svg, 'image/svg+xml');
          if (xml.querySelector('parsererror')) throw new Error(xml.querySelector('parsererror').textContent);
          const root = xml.documentElement;
          if (root.localName !== 'svg') throw new Error('no SVG root');
          const box = (root.getAttribute('viewBox') || '').trim().split(/\s+/).map(Number);
          if (box.length !== 4 || !box.every(Number.isFinite) || box[2] <= 0 || box[3] <= 0) throw new Error('invalid viewBox');
          if (!root.querySelector('text') || !root.querySelector('path,rect,line,polygon')) throw new Error('missing labels/shapes');
          root.setAttribute('data-mermaid-source-sha256', hash);
          root.setAttribute('role', 'img');
          root.setAttribute('aria-label', title);
          const titleNode = xml.createElementNS('http://www.w3.org/2000/svg', 'title');
          titleNode.textContent = title;
          root.insertBefore(titleNode, root.firstChild);
          const output = new XMLSerializer().serializeToString(root);
          document.body.innerHTML = output;
          const bounds = document.querySelector('svg').getBoundingClientRect();
          if (bounds.width <= 0 || bounds.height <= 0) throw new Error('empty rendered bounds');
          return output + '\n';
        }, { src: item.src, hash, title, config: renderConfig(hash) });
        const unsafe = svgSafetyIssue(result);
        if (unsafe) throw new Error(unsafe);
        rendered.push({ ...item, svg: result });
        console.log(`  OK ${item.file} #${item.index} svg=${Buffer.byteLength(result)}b`);
      } catch (error) {
        failed++;
        console.error(`  FAIL ${item.file} #${item.index}: ${error.message}`);
      } finally { await page.close(); }
    }
  } finally { await browser.close(); }
  console.log(`  ${work.length - failed}/${work.length} diagrams rendered in ${files.length} file(s); external requests=${requests}`);
  if (failed || requests) throw new Error(`${failed} render failure(s), ${requests} attempted external request(s)`);
  // Do not partially refresh offline figures if any target failed.
  if (wantsFigures) {
    for (const item of manualWork(rendered)) {
      const dir = path.join(path.dirname(item.file), 'figures');
      const destination = path.join(dir, figureName(item.index));
      if (options.has('--write-manual-figures')) {
        fs.mkdirSync(dir, { recursive: true });
        fs.writeFileSync(destination, item.svg, 'utf8');
      } else if (fs.readFileSync(destination, 'utf8') !== item.svg) {
        throw new Error(`offline figure differs; regenerate with the pinned tools: ${destination}`);
      }
    }
    console.log(`render-mermaid: 6/6 offline figures ${options.has('--write-manual-figures') ? 'written' : 'byte-matched'}`);
  }
}

if (require.main === module) main().catch((error) => {
  console.error(`render-mermaid: ${error.message}`); process.exitCode = 1;
});

module.exports = { extractBlocks, canonical, digest, renderConfig, svgSafetyIssue, checkFigureSources, main };
