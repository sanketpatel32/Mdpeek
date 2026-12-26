// Executed only against the packaged, single-file UI on the Linux CI runner.
import assert from "node:assert/strict";
import istanbul from "istanbul-lib-coverage";
import { mkdir, writeFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
import { chromium } from "playwright";
import axe from "axe-core";

const coverage = istanbul.createCoverageMap({});
async function record(page) {
  const map = await page.evaluate(() => window.__coverage__);
  assert.ok(map && Object.keys(map).length > 10, "Missing UI coverage");
  coverage.merge(map);
}
async function command(page, label) {
  await page.getByRole("button", { name: "Commands", exact: true }).click();
  const input = page.getByPlaceholder("Search commands");
  await input.fill(label);
  await input.press("Enter");
}
async function documents(browser) {
  const page = await browser.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.addInitScript(() => {
    const path = "/notes/Long.md";
    window.ipc = {
      postMessage(raw) {
        const m = JSON.parse(raw);
        let data;
        if (m.op === "init")
          data = {
            settings: { page_width: "standard", editor_word_wrap: true },
            templates: [],
            session: {
              open_paths: [path],
              active: 0,
              name: "Notes",
              other_spaces: [],
              pinned_paths: [],
              recent_paths: [],
              document_positions: {},
            },
          };
        if (m.op === "read")
          data = {
            name: "Long.md",
            path,
            kind: "Markdown",
            mode: "Split",
            text:
              "# Chapter one\n\n" +
              "A long paragraph with text.\n\n".repeat(4500) +
              "## End",
          };
        if (m.op === "history")
          data =
            m.index == null
              ? ["2026-12-26 09:10:00 · 20 B", "2026-12-25 10:30:00 · 22 B"]
              : "Before\nsame\nOther";
        if (m.op === "dictionary")
          data = [
            btoa("SET UTF-8\nTRY abcdefghijklmnopqrstuvwxyz\n"),
            btoa("2\nword\nsame\n"),
          ];
        queueMicrotask(() => window.reply({ id: m.id, data }));
      },
    };
  });
  await page.goto(pathToFileURL(resolve("ui/dist/index.html")).href);
  await page.locator(".reader h2").waitFor();
  assert.ok((await page.locator(".cm-line").count()) < 200);
  await page.locator(".reader").evaluate((el) => {
    el.scrollTop = 480;
    window.lastBlock = el.querySelector("h2");
  });
  await page
    .getByText("Chapter one", { exact: true })
    .and(page.locator(".section-title"))
    .waitFor();
  const editor = page.locator(".cm-content");
  await editor.focus();
  await page.keyboard.press("Control+Home");
  await page.keyboard.press("End");
  await page.keyboard.type(" revised");
  await page.waitForFunction(() =>
    document.querySelector(".reader h1")?.textContent.endsWith("revised"),
  );
  assert.ok(
    await page.evaluate(
      () => window.lastBlock === document.querySelector(".reader h2"),
    ),
  );
  await page.keyboard.press("Control+a");
  await page.keyboard.insertText("word\nsame\nNew");
  await command(page, "Version history");
  await page.locator(".timeline button").first().click();
  const restore = page.getByText("Restore this change", { exact: true });
  assert.equal(await restore.count(), 2);
  await restore.last().click();
  await page.waitForFunction(
    () =>
      document.querySelector(".cm-line:last-child")?.textContent === "Other",
  );
  await command(page, "Personal dictionary");
  await page.getByRole("button", { name: /Check with/ }).click();
  await page.getByText(/1 unknown words/).waitFor();
  assert.deepEqual(errors, []);
  await record(page);
  await page.close();
}
const browser = await chromium.launch({
  args: ["--allow-file-access-from-files"],
});
await mkdir("quality-results", { recursive: true });
try {
  for (const colorScheme of ["light", "dark"]) {
    for (const width of [390, 1280]) {
      const page = await browser.newPage({
        colorScheme,
        viewport: { width, height: 768 },
      });
      const issues = [];
      page.on("pageerror", (error) => issues.push(error.message));
      await page.goto(pathToFileURL(resolve("ui/dist/index.html")).href);
      await page
        .getByRole("button", { name: /New Markdown/ })
        .first()
        .click();
      const source = page.getByRole("textbox", { name: "Source", exact: true });
      await source.fill("# Writing\n\nNote note notes");
      await page.keyboard.press("Control+h");
      await page.getByPlaceholder("Find in file").fill("note");
      await page.getByRole("button", { name: "Whole word" }).click();
      await page.getByText("2 matches", { exact: true }).waitFor();
      await page.keyboard.press("Escape");
      await page.mouse.move(0, 0);
      await page.screenshot({
        path: "quality-results/" + colorScheme + "-" + width + "-editor.png",
        caret: "hide",
        animations: "disabled",
      });
      await page.keyboard.press("Control+,");
      const settings = page.getByRole("dialog", { name: "Settings" });
      await settings.waitFor();
      await page.addScriptTag({ content: axe.source });
      const violations = await page.evaluate(async () =>
        (
          await window.axe.run(document.querySelector("dialog[open]"))
        ).violations.map((v) => ({
          id: v.id,
          impact: v.impact,
          targets: v.nodes.map((n) => n.target),
        })),
      );
      const prefix = "quality-results/" + colorScheme + "-" + width;
      await writeFile(prefix + ".json", JSON.stringify(violations, null, 2));
      assert.deepEqual(
        violations.filter(
          (v) => v.impact === "critical" || v.impact === "serious",
        ),
        [],
      );
      assert.equal(
        await settings.evaluate((el) => el.scrollWidth <= el.clientWidth),
        true,
      );
      await page.mouse.move(0, 0);
      const search = page.getByRole("searchbox");
      await search.focus();
      await settings.screenshot({ path: prefix + ".png", caret: "hide" });
      // Compare the results themselves. The search icon can rasterize
      // differently when Chromium repaints the focused field.
      const shot = () =>
        settings.locator(".preferences").screenshot({ animations: "disabled" });
      const before = await shot();
      await search.fill("spell");
      await page
        .getByRole("checkbox", { name: "Spell checking", exact: true })
        .waitFor();
      await search.fill("");
      const after = await shot();
      if (!before.equals(after)) {
        await writeFile(prefix + "-before.png", before);
        await writeFile(prefix + "-after.png", after);
      }
      await page.keyboard.press("Escape");
      await source.focus();
      await page.keyboard.press("Control+g");
      await page.getByLabel("Line number", { exact: true }).fill("3");
      await page.keyboard.press("Enter");
      await page.waitForFunction(
        () => document.activeElement?.selectionStart === 11,
      );
      await page.keyboard.press("Control+h");
      await page.getByPlaceholder("Find in file").fill("note");
      await page.getByRole("button", { name: "Whole word" }).click();
      await page.getByPlaceholder("Replace with").fill("draft");
      await page
        .getByRole("button", { name: "Replace all", exact: true })
        .click();
      await page
        .getByRole("dialog", { name: "Review replacement" })
        .getByRole("button", { name: "Replace all" })
        .click();
      assert.equal(await source.inputValue(), "# Writing\n\ndraft draft notes");
      await page.getByRole("button", { name: "Undo", exact: true }).click();
      assert.equal(await source.inputValue(), "# Writing\n\nNote note notes");
      await page.getByRole("button", { name: "Commands", exact: true }).click();
      const commands = page.getByPlaceholder("Search commands");
      await commands.fill("osp");
      await page.getByRole("button", { name: "Open second pane" }).waitFor();
      await commands.press("Enter");
      assert.equal(
        await page.getByLabel("Second document").inputValue(),
        "# Writing\n\nNote note notes",
      );
      await page.waitForFunction(async () => {
        const db = await new Promise((resolve, reject) => {
          const request = indexedDB.open("mdpeek-drafts");
          request.onsuccess = () => resolve(request.result);
          request.onerror = () => reject(request.error);
        });
        const records = await new Promise((resolve) => {
          const read = db.transaction("drafts").objectStore("drafts").getAll();
          read.onsuccess = () => resolve(read.result);
        });
        db.close();
        return records.some(
          (row) => row.text === "# Writing\n\nNote note notes",
        );
      });
      await record(page);
      await page.reload();
      await page
        .getByRole("dialog", { name: "Recover drafts" })
        .getByRole("button", { name: /Untitled/ })
        .click();
      assert.equal(await source.inputValue(), "# Writing\n\nNote note notes");
      if (width === 1280) {
        await command(page, "Manage text extensions");
        await page.getByText("Review permissions", { exact: true }).click();
        await page.getByText("Allow and install", { exact: true }).click();
        await page.keyboard.press("Escape");
        await source.selectText();
        await command(page, "Extension · Uppercase selection");
        await page
          .getByText("Apply change", { exact: true })
          .click({ timeout: 5000 })
          .catch(async (err) => {
            throw Error(
              err.message + " " + (await page.locator("body").innerText()),
            );
          });
        assert.equal(await source.inputValue(), "# WRITING\n\nNOTE NOTE NOTES");
        await command(page, "Manage text extensions");
        await page.getByLabel("Extension JSON").fill(
          JSON.stringify({
            name: "Read only",
            permissions: ["read-selection"],
            code: 'return {document:"denied"};',
          }),
        );
        await page.getByText("Review permissions", { exact: true }).click();
        await page.getByText("Allow and install", { exact: true }).click();
        await page.keyboard.press("Escape");
        await command(page, "Extension · Read only");
        await page
          .getByText("Extension permission denied.", { exact: true })
          .waitFor();
        assert.equal(await source.inputValue(), "# WRITING\n\nNOTE NOTE NOTES");
        await command(page, "Print preview");
        await page.getByLabel("Preset name").fill("Draft");
        await page.getByText("Save preset", { exact: true }).click();
        await page.keyboard.press("Escape");
        await command(page, "Print preview");
        assert.equal(
          await page.getByLabel("Saved presets").inputValue(),
          "Draft",
        );
        await page.getByLabel("Preset name").fill("Proof");
        await page.getByLabel("Font size").fill("23");
        await page.getByText("Save preset", { exact: true }).click();
        await page.getByLabel("Saved presets").selectOption("Draft");
        assert.equal(await page.getByLabel("Font size").inputValue(), "16");
        await page.getByLabel("Saved presets").selectOption("Proof");
        assert.equal(await page.getByLabel("Font size").inputValue(), "23");
        await page.keyboard.press("Escape");
        await command(page, "Settings");
        await page.getByLabel("Use separate settings").check();
        await page.getByRole("checkbox", { name: /Vim editing/ }).check();
        await page.keyboard.press("Escape");
        const editor = page.locator(".cm-content");
        await editor.focus();
        await page.keyboard.type("ggdw");
        await page.waitForFunction(
          () => document.querySelector(".cm-line")?.textContent === "WRITING",
        );
        await page.keyboard.type("u");
        await page.waitForFunction(
          () => document.querySelector(".cm-line")?.textContent === "# WRITING",
        );
        await page.getByRole("button", { name: "Spaces", exact: true }).click();
        await page.getByRole("button", { name: /Rename space/ }).click();
        const field = page.getByLabel("Space name", { exact: true });
        await field.fill("Journal");
        await field.press("Enter");
        await page.waitForFunction(
          () =>
            JSON.parse(localStorage.getItem("mdpeek.preferences")).spaces
              .Journal?.options?.view.vim === true,
        );
        const saved = await page.evaluate(() =>
          JSON.parse(localStorage.getItem("mdpeek.preferences")),
        );
        assert.ok(!saved.vim && !saved.spaces.Default);
        await command(page, "Settings");
        await page.getByLabel("Use separate settings").uncheck();
        assert.equal(
          await page.getByRole("checkbox", { name: /Vim editing/ }).isChecked(),
          false,
        );
        await page.keyboard.press("Escape");
        await source.waitFor();
      }
      await record(page);
      assert.deepEqual(issues, []);
      assert.ok(
        before.equals(after),
        "Settings layout changed after clearing search",
      );
      await page.close();
    }
  }
  await documents(browser);
} finally {
  await browser.close();
  await writeFile(
    "quality-results/coverage.json",
    JSON.stringify({ total: coverage.getCoverageSummary() }),
  );
  await writeFile(
    "quality-results/files.json",
    JSON.stringify(
      Object.fromEntries(
        coverage
          .files()
          .map((f) => [f, coverage.fileCoverageFor(f).toSummary()]),
      ),
    ),
  );
}
