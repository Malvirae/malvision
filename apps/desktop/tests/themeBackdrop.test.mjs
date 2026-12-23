import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const desktopDir = path.resolve(__dirname, "..");

function readDesktopFile(relPath) {
  return fs.readFileSync(path.join(desktopDir, relPath), "utf8");
}

function extractThemeBlock(css, selector) {
  const idx = css.indexOf(selector);
  assert.notEqual(idx, -1, `Missing theme selector: ${selector}`);
  const open = css.indexOf("{", idx);
  const close = css.indexOf("}", open);
  assert.notEqual(open, -1);
  assert.notEqual(close, -1);
  return css.slice(open + 1, close);
}

test("index.html does not override body/html background with inline shorthand styles", () => {
  const html = readDesktopFile("index.html");
  assert.doesNotMatch(html, /<html[^>]*style\s*=\s*["'][^"']*background/i);
  assert.doesNotMatch(html, /<body[^>]*style\s*=\s*["'][^"']*background/i);
});

test("theme.css defines colored static multi-gradient backdrops for both dark and light modes", () => {
  const themeCss = readDesktopFile("src/styles/theme.css");

  const darkBlock = extractThemeBlock(themeCss, '[data-theme="dark"]');
  const lightBlock = extractThemeBlock(themeCss, '[data-theme="light"]');

  for (const [name, block] of [
    ["dark", darkBlock],
    ["light", lightBlock],
  ]) {
    assert.match(block, /--bg-app\s*:\s*#[0-9a-fA-F]{6}/, `${name} must define --bg-app`);
    assert.doesNotMatch(
      block,
      /--bg-app\s*:\s*#(?:000000|05070d)\b/i,
      `${name} --bg-app must not collapse to near-black #000000/#05070D`,
    );
    assert.match(block, /--app-backdrop\s*:/, `${name} must define --app-backdrop`);
    const radialCount = (block.match(/radial-gradient\(/g) ?? []).length;
    const linearCount = (block.match(/linear-gradient\(/g) ?? []).length;
    assert.ok(radialCount >= 3, `${name} should have at least 3 static radial-gradients`);
    assert.ok(linearCount >= 1, `${name} should have a base linear-gradient`);
  }

  // Light mode base must stay bright (high RGB channels)
  const lightHexMatch = lightBlock.match(/--bg-app\s*:\s*#([0-9a-fA-F]{6})/);
  assert.ok(lightHexMatch, "light --bg-app hex color missing");
  const lightHex = lightHexMatch[1];
  const r = Number.parseInt(lightHex.slice(0, 2), 16);
  const g = Number.parseInt(lightHex.slice(2, 4), 16);
  const b = Number.parseInt(lightHex.slice(4, 6), 16);
  assert.ok(r >= 200 && g >= 200 && b >= 200, `light --bg-app must be bright, got #${lightHex}`);

  assert.match(themeCss, /body\s*\{[^}]*background-color\s*:\s*var\(--bg-app\)/s);
  assert.match(themeCss, /body\s*\{[^}]*background-image\s*:\s*var\(--app-backdrop\)/s);
});

test("stylesheets keep zero infinite animations, filter blurs, will-change or feTurbulence", () => {
  for (const rel of [
    "src/styles/theme.css",
    "src/styles/obsidian-glass.css",
    "src/styles/animations.css",
  ]) {
    const css = readDesktopFile(rel);
    const codeOnly = css.replace(/\/\*[\s\S]*?\*\//g, "");
    assert.doesNotMatch(codeOnly, /\binfinite\b/i, `${rel} must not contain infinite animations`);
    assert.doesNotMatch(codeOnly, /feTurbulence/i, `${rel} must not contain feTurbulence`);
    assert.doesNotMatch(codeOnly, /will-change\s*:/i, `${rel} must not contain will-change`);
    assert.doesNotMatch(
      codeOnly,
      /(?<!backdrop-)filter\s*:\s*blur\(/i,
      `${rel} must not contain filter: blur(...)`,
    );
  }
});
