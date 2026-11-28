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
// The diagrams are parsed and rendered with the mermaid build you name here. The landing page loads
// its own copy from a CDN at view time, so a green run proves the sources parse — not that the page
// looks right.
const fs = require('fs');
const path = require('path');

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

function blocksOf(file) {
  const text = fs.readFileSync(file, 'utf8');
  const extension = path.extname(file).toLowerCase();
  const blocks = [];
  let match;
  if (extension === '.md' || extension === '.markdown') {
    const fenced = /```mermaid\r?\n([\s\S]*?)```/g;
    while ((match = fenced.exec(text)) !== null) blocks.push(match[1]);
    return blocks;
  }
  if (extension === '.html' || extension === '.htm') {
    const pre = /<pre[^>]*\bclass="[^"]*\bmermaid\b[^"]*"[^>]*>([\s\S]*?)<\/pre>/gi;
    while ((match = pre.exec(text)) !== null) blocks.push(decodeEntities(match[1]));
    return blocks;
  }
  fail(`I do not know how to read diagrams from ${file} (expected .md or .html)`);
}

async function main() {
  const files = process.argv.slice(2);
  if (files.length === 0) fail('name at least one Markdown or HTML file');

  const work = [];
  let empty = 0;
  for (const file of files) {
    if (!fs.existsSync(file)) fail(`${file} does not exist`);
    const blocks = blocksOf(file);
    if (blocks.length === 0) {
      console.error(`  EMPTY ${path.basename(file)} — no diagrams found; that is a failure, not a pass`);
      empty++;
      continue;
    }
    blocks.forEach((src, index) => work.push({ file: path.basename(file), index: index + 1, src }));
  }

  const { chromium } = playwright();
  const bundle = mermaidBundle();
  const browser = await chromium.launch({
    args: ['--no-sandbox'],
    executablePath: process.env.CHROME_PATH || undefined,
  });
  const page = await browser.newPage();
  await page.setContent('<html><body><div id="host"></div></body></html>');
  // The UMD bundle defines window.mermaid as a classic script. The ESM entry cannot be imported
  // from an about:blank document, which is what timed out the first time this was attempted.
  await page.addScriptTag({ path: bundle });
  await page.evaluate(() => {
    window.mermaid.initialize({ startOnLoad: false, theme: 'neutral' });
    window.__ready = true;
  });
  await page.waitForFunction(() => window.__ready === true, null, { timeout: 20000 });

  let failed = 0;
  for (let i = 0; i < work.length; i++) {
    const item = work[i];
    const result = await page.evaluate(
      async ({ src, id }) => {
        try {
          await window.mermaid.parse(src);
          const { svg } = await window.mermaid.render(id, src);
          return { ok: true, bytes: svg.length };
        } catch (error) {
          return { ok: false, error: String((error && error.message) || error) };
        }
      },
      { src: item.src, id: `diagram${i}` },
    );
    if (!result.ok) failed++;
    console.log(
      `  ${result.ok ? 'OK  ' : 'FAIL'} ${item.file} #${item.index}` +
        (result.ok ? ` svg=${result.bytes}b` : ` :: ${result.error.split('\n')[0]}`),
    );
  }
  await browser.close();

  console.log(`  ${work.length - failed}/${work.length} diagrams rendered in ${files.length - empty} file(s)`);
  if (failed || empty) {
    console.error(`render-mermaid: ${failed} render failure(s), ${empty} file(s) with no diagrams`);
    process.exitCode = 1;
  }
}

main().catch((error) => {
  console.error(`render-mermaid: ${error.message}`);
  process.exitCode = 2;
});
