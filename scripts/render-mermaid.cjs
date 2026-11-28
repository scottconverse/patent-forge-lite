// Renders every ```mermaid block in the given Markdown files with the mermaid 12.3.0 already on
// this machine, through Playwright's Chromium. Prints one line per diagram.
const fs = require('fs');
const path = require('path');
const { chromium } = require('C:/Users/scott/Desktop/Code/rigwell/desktop/node_modules/playwright');

const MERMAID = 'C:/Users/scott/Documents/Codex/2026-11-20/files-pasted-by-the-user-you/work/civiccast-lite-mermaid-check/node_modules/mermaid/dist/mermaid.min.js';

const files = process.argv.slice(2);
const diagrams = [];
for (const file of files) {
  const text = fs.readFileSync(file, 'utf8');
  const re = /```mermaid\r?\n([\s\S]*?)```/g;
  let match;
  while ((match = re.exec(text)) !== null) {
    diagrams.push({ file: path.basename(file), src: match[1] });
  }
}

(async () => {
  const browser = await chromium.launch({
    args: ['--no-sandbox'],
    executablePath: process.env.CHROME_PATH || undefined,
  });
  const page = await browser.newPage();
  await page.setContent('<html><body><div id="host"></div></body></html>');
  // The UMD bundle defines window.mermaid as a classic script; the ESM entry cannot be imported
  // from a blank page (file:// modules are blocked), which is what timed out first.
  await page.addScriptTag({ path: MERMAID });
  await page.evaluate(() => {
    window.__mermaid = window.mermaid;
    window.__mermaid.initialize({ startOnLoad: false, theme: 'neutral' });
    window.__ready = true;
  });
  await page.waitForFunction(() => window.__ready === true, null, { timeout: 20000 });

  let failed = 0;
  for (let i = 0; i < diagrams.length; i++) {
    const d = diagrams[i];
    const result = await page.evaluate(
      async ({ src, id }) => {
        try {
          await window.__mermaid.parse(src);
          const { svg } = await window.__mermaid.render(id, src);
          return { ok: true, bytes: svg.length };
        } catch (error) {
          return { ok: false, error: String((error && error.message) || error) };
        }
      },
      { src: d.src, id: 'diagram' + i },
    );
    if (!result.ok) failed++;
    console.log(
      `  ${result.ok ? 'OK  ' : 'FAIL'} ${d.file} #${i + 1}` +
        (result.ok ? ` svg=${result.bytes}b` : ` :: ${result.error.split('\n')[0]}`),
    );
  }
  await browser.close();
  console.log(`  ${diagrams.length - failed}/${diagrams.length} diagrams rendered`);
  if (failed) process.exitCode = 1;
})().catch((error) => {
  console.error('renderer failed:', error.message);
  process.exitCode = 2;
});
