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
    const releases = 'https://github.com/scottconverse/patent-forge-lite/releases/';
    const windows = `${releases}download/v0.2.2/patent-forge-lite-0.2.2-x64.exe`;
    const macos = `${releases}download/v0.2.2/patent-forge-lite-0.2.2-macos-arm64.zip`;
    const linux = `${releases}download/v0.2.2/patent-forge-lite-0.2.2-linux-x64.tar.gz`;
    async function checkReleaseLinks() {
      assert.equal(await page.locator('#windows-download').getAttribute('href'), windows);
      assert.equal(await page.locator('#platform-downloads').getAttribute('href'), `${releases}tag/v0.2.2`);
      for (const [platform, url] of [
        ['windows', windows],
        ['macos', macos],
        ['linux', linux],
      ]) {
        const card = page.locator(`#install [data-platform="${platform}"]`);
        assert.equal(await card.locator(`a[href="${url}"]`).count(), 1);
        assert.equal(await card.locator(`a[href="${url}.sha256"]`).count(), 1);
        assert((await card.locator('h3').innerText()).includes('v0.2.2'));
      }
      const windowsText = (await page.locator('#install [data-platform="windows"]').innerText()).toLowerCase();
      for (const fact of ['installed over v0.2.1', 'windows 11', 'hkcu']) {
        assert(windowsText.includes(fact), `Windows post-publication install fact missing: ${fact}`);
      }
      const macText = (await page.locator('#install [data-platform="macos"]').innerText()).toLowerCase();
      for (const limit of ['ad-hoc', 'not developer id signed or notarized', 'gatekeeper',
        'not a dmg', '13.0', 'metadata', 'not validated runtime support', 'app translocation', 'spctl']) {
        assert(macText.includes(limit), `Mac trust/metadata/proof limit missing: ${limit}`);
      }
      const linuxText = (await page.locator('#install [data-platform="linux"]').innerText()).toLowerCase();
      for (const limit of ['glibc 2.39', 'ubuntu 24.04', 'no package signature',
        'identical elf', 'no fresh clean-desktop test', 'linux mint 22.3',
        './patent-forge-lite-0.2.2-linux-x64/pfl-desktop']) {
        assert(linuxText.includes(limit), `Linux ABI/path/proof limit missing: ${limit}`);
      }
      const notice = await page.locator('#install .notice').innerText();
      assert(notice.includes('without launching the app') && notice.includes("folder's presence"));
      assert(notice.includes('not a clean-guest or interactive acceptance pass'));
      assert(notice.includes('immutable') && notice.includes('tagged') && notice.includes('current online manual'));
    }
    await checkReleaseLinks();
    if (process.argv.includes('--self-test')) {
      for (const [selector, wrong] of [
        ['#windows-download', `${releases}download/v0.1.0/patent-forge-lite-0.1.0-x64.exe`],
        ['#platform-downloads', `${releases}latest`],
        ['#install [data-platform="macos"] a[href$=".zip"]', `${releases}download/v0.1.0/patent-forge-lite-v0.1.0-macos-arm64.zip`],
        ['#install [data-platform="linux"] a[href$=".tar.gz"]', linux.replace('linux-x64.tar.gz', 'linux-x64-candidate.tar.gz')],
        ['#install [data-platform="macos"] a[href$=".sha256"]', `${macos}.sha256.missing`],
        ['#install [data-platform="linux"] a[href$=".sha256"]', `${linux}.sha256.missing`],
      ]) {
        // Keep the node identity: changing href must not invalidate its restoration selector.
        const link = await page.locator(selector).elementHandle();
        assert(link, `negative link fixture missing: ${selector}`);
        const original = await link.getAttribute('href');
        await link.evaluate((node, href) => node.setAttribute('href', href), wrong);
        await assert.rejects(checkReleaseLinks);
        await link.evaluate((node, href) => node.setAttribute('href', href), original);
        await link.dispose();
      }
      for (const [platform, before, after] of [
        ['macos', 'Not Developer ID signed or notarized', 'Apple trusted'],
        ['macos', 'not validated runtime support', 'validated runtime support'],
        ['linux', '2.39', '2.28'],
        ['linux', 'no fresh clean-desktop test', 'fresh clean-desktop test passed'],
      ]) {
        const paragraph = page.locator(`#install [data-platform="${platform}"] p`).first();
        const original = await paragraph.innerText();
        assert(original.includes(before), `negative limit fixture no longer mutates: ${before}`);
        await paragraph.evaluate((node, text) => { node.textContent = text; }, original.replace(before, after));
        await assert.rejects(checkReleaseLinks);
        await paragraph.evaluate((node, text) => { node.textContent = text; }, original);
      }
      await checkReleaseLinks();
      console.log('PASS: 6 exact-platform link and 4 trust/ABI/proof mutations rejected');
      // Reproduce the original long-filename regression in memory, never edit the page.
      await page.addStyleTag({ content: '.install{grid-template-columns:repeat(3,1fr)} @media(max-width:900px){.install{grid-template-columns:1fr}}' });
      for (const width of [1200, 390]) {
        assert((await measure(width)).documentWidth > width + 1, `old-grid mutation did not reproduce overflow at ${width}`);
      }
      console.log('PASS: old grid sizing reproduces overflow at 1200px and 390px');
    }
    console.log(JSON.stringify({
      result: 'PASS', navigation: 'architecture/install clicked', localDiagrams: 4,
      releaseLinks: 'Windows x64, Apple Silicon and Linux x64 v0.2.2 with exact checksums and limits',
      externalRequestsBlocked: blockedRequests, productionCdnExecuted: false,
    }));
  } finally {
    await browser.close();
  }
}
main().catch(error => { console.error(error); process.exitCode = 1; });
