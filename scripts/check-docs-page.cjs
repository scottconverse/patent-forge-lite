#!/usr/bin/env node
// Windowless local-page checks. Uses the same installed dependencies/environment as
// render-mermaid.cjs: MERMAID_BUNDLE, PLAYWRIGHT_MODULE (optional), CHROME_PATH (optional).
// No dependency installation, screenshots, desktop app or external HTTP request is allowed.
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require(process.env.PLAYWRIGHT_MODULE || 'playwright');

async function main() {
  assert(process.env.MERMAID_BUNDLE, 'set MERMAID_BUNDLE to the installed Mermaid bundle');
  const browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || undefined,
    headless: true,
  });
  try {
    const page = await browser.newPage();
    let blockedRequests = 0;
    await page.route(/^https?:/, route => {
      blockedRequests++;
      return route.abort();
    });
    await page.goto(pathToFileURL(path.resolve(__dirname, '../docs/index.html')).href, { waitUntil: 'load' });
    await page.evaluate(() => document.fonts.ready);
    await page.addScriptTag({ path: process.env.MERMAID_BUNDLE });
    await page.evaluate(async () => {
      mermaid.initialize({ startOnLoad: false, theme: 'neutral', securityLevel: 'strict' });
      await mermaid.run({ querySelector: '.mermaid' });
    });
    async function measure(width) {
      await page.setViewportSize({ width, height: 900 });
      return page.evaluate(() => {
        const links = document.querySelector('nav .links');
        return {
          viewport: innerWidth,
          documentWidth: document.documentElement.scrollWidth,
          navRight: links.getBoundingClientRect().right,
          navVisible: getComputedStyle(links).display !== 'none',
          imagesLoaded: [...document.images].every(image => image.complete && image.naturalWidth > 0),
          diagrams: [...document.querySelectorAll('.mermaid svg')].map(svg => {
            const rect = svg.getBoundingClientRect();
            return rect.width > 0 && rect.height > 0;
          }),
        };
      });
    }
    for (const width of [1200, 900, 820, 390]) {
      const state = await measure(width);
      console.log(JSON.stringify(state));
      assert(state.documentWidth <= width + 1, `document overflows at ${width}`);
      assert(!state.navVisible || state.navRight <= width, `navigation overflows at ${width}`);
      assert(state.imagesLoaded && state.diagrams.length === 4 && state.diagrams.every(Boolean));
    }
    await page.setViewportSize({ width: 1200, height: 900 });
    await page.locator('nav a[href="#architecture"]').click();
    await page.waitForFunction(() => location.hash === '#architecture' && scrollY > 100);
    await page.locator('nav a[href="#install"]').click();
    await page.waitForFunction(() => location.hash === '#install');
    assert.equal(await page.locator('#install .platform').count(), 3);
    assert.equal(await page.locator('#install .notice').count(), 1);
    if (process.argv.includes('--self-test')) {
      // Reproduce the original long-filename regression in memory, never edit the page.
      await page.addStyleTag({ content: '.install{grid-template-columns:repeat(3,1fr)} @media(max-width:900px){.install{grid-template-columns:1fr}}' });
      for (const width of [1200, 390]) {
        assert((await measure(width)).documentWidth > width + 1, `old-grid mutation did not reproduce overflow at ${width}`);
      }
      console.log('PASS: old grid sizing reproduces overflow at 1200px and 390px');
    }
    console.log(JSON.stringify({
      result: 'PASS', navigation: 'architecture/install clicked', localDiagrams: 4,
      externalRequestsBlocked: blockedRequests, productionCdnExecuted: false,
    }));
  } finally {
    await browser.close();
  }
}
main().catch(error => { console.error(error); process.exitCode = 1; });
