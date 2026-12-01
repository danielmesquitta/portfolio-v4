import { expect, test, type Page } from "@playwright/test";

// Most tests skip the splash screen: an inline script hides it when this
// session flag is set. The splash has its own tests at the end.
test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => sessionStorage.setItem("splash", "1"));
});

/** Opens a page and waits until the WebAssembly has made it interactive. */
async function open(page: Page, path: string) {
  await page.goto(path);
  await expect(page.locator("html[data-hydrated]")).toHaveCount(1, { timeout: 30_000 });
}

const isPhone = (name: string) => name === "phone";

test.describe("languages", () => {
  for (const [path, lang, headline] of [
    ["/", "en", "I make slow"],
    ["/en", "en", "I make slow"],
    ["/pt", "pt", "Acelero"],
    ["/es", "es", "Acelero"],
  ]) {
    test(`${path} shows the ${lang} page`, async ({ page }) => {
      await open(page, path);
      await expect(page.locator("html")).toHaveAttribute("lang", lang);
      await expect(page.locator("h1")).toContainText(headline);
    });
  }

  test("the language switch changes the text and the address", async ({ page }) => {
    await open(page, "/");
    await page.locator("header").getByRole("link", { name: "Português" }).click();
    await expect(page).toHaveURL(/\/pt$/);
    await expect(page.locator("h1")).toContainText("Acelero");
    await page.locator("header").getByRole("link", { name: "English" }).click();
    await expect(page).toHaveURL(/\/$/);
    await expect(page.locator("h1")).toContainText("I make slow");
  });
});

test.describe("a Portuguese browser", () => {
  test.use({ locale: "pt-BR" });

  test("goes from / to /pt", async ({ page }) => {
    await open(page, "/");
    await expect(page).toHaveURL(/\/pt$/);
    await expect(page.locator("h1")).toContainText("Acelero");
  });
});

test("an unknown address answers 404", async ({ page }) => {
  const response = await page.goto("/no-such-page");
  expect(response?.status()).toBe(404);
  await expect(page.locator("h1")).toHaveText("404");
});

test("a 404 under /pt is in Portuguese", async ({ page }) => {
  const response = await page.goto("/pt/nada");
  expect(response?.status()).toBe(404);
  await expect(page.locator("html")).toHaveAttribute("lang", "pt");
  await expect(page.getByText("Esta página não existe.")).toBeVisible();
});

test("the numbers count up to their final value", async ({ browser, baseURL }) => {
  const page = await browser.newPage({ baseURL, reducedMotion: "no-preference" });
  await page.addInitScript(() => sessionStorage.setItem("splash", "1"));
  await open(page, "/");
  const stats = page.locator("section[aria-labelledby=belief-heading] ul");
  await stats.scrollIntoViewIfNeeded();
  await expect(stats).toContainText("$4.5M", { timeout: 5_000 });
  await expect(stats).toContainText("20%");
  await page.close();
});

test("the page never scrolls sideways", async ({ page }) => {
  await open(page, "/");
  for (const lang of ["/", "/pt", "/es"]) {
    await open(page, lang);
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow, `sideways overflow on ${lang}`).toBeLessThanOrEqual(0);
  }
});

test.describe("quick menu", () => {
  test.beforeEach(({}, info) => test.skip(isPhone(info.project.name), "desktop only"));

  test("opens with the shortcut, filters, and closes with Escape", async ({ page }) => {
    await open(page, "/");
    await page.keyboard.press("ControlOrMeta+k");
    const menu = page.getByRole("dialog", { name: "Quick menu" });
    await expect(menu).toBeVisible();

    await page.keyboard.type("email");
    await expect(menu.getByRole("option")).toHaveText(["Copy email address"]);

    await page.getByRole("combobox").fill("kubernetes");
    await expect(menu).toContainText('No result for "kubernetes".');

    await page.keyboard.press("Escape");
    await expect(menu).toBeHidden();
  });

  test("Enter goes to a section", async ({ page }) => {
    await open(page, "/");
    await page.getByRole("button", { name: /Search/ }).click();
    await page.keyboard.type("writing");
    await page.keyboard.press("Enter");
    await expect(page).toHaveURL(/#writing$/);
    await expect(page.getByRole("dialog", { name: "Quick menu" })).toBeHidden();
  });

  test("opens the terminal, which runs commands", async ({ page }) => {
    await open(page, "/");
    await page.keyboard.press("ControlOrMeta+k");
    await page.keyboard.type("terminal");
    await page.keyboard.press("Enter");
    const terminal = page.getByRole("dialog", { name: "Terminal" });
    await expect(terminal).toBeVisible();

    const input = terminal.getByRole("textbox", { name: "Command" });
    await input.fill("whoami");
    await input.press("Enter");
    await expect(terminal.getByRole("log")).toContainText("Backend engineer at Reddit.");

    await input.fill("deploy");
    await input.press("Enter");
    await expect(terminal.getByRole("log")).toContainText("Command not found: deploy.");

    await input.fill("exit");
    await input.press("Enter");
    await expect(terminal).toBeHidden();
  });
});

test("Ask AI answers that it is not connected yet", async ({ page }, info) => {
  await open(page, "/");
  if (isPhone(info.project.name)) {
    await page.getByRole("button", { name: "Open the menu" }).click();
    await page.getByRole("button", { name: "Ask AI" }).click();
  } else {
    await page.keyboard.press("ControlOrMeta+k");
    await page.keyboard.type("ask");
    await page.keyboard.press("Enter");
  }
  const panel = page.getByRole("dialog", { name: "Ask about my work" });
  await expect(panel).toBeVisible();
  await panel.getByRole("button", { name: "Which languages does he use?" }).click();
  await expect(panel.getByRole("log")).toContainText("The assistant is not connected yet.");
});

test.describe("phone menu", () => {
  test.beforeEach(({}, info) => test.skip(!isPhone(info.project.name), "phone only"));

  test("opens, and a link closes it and goes to the section", async ({ page }) => {
    await open(page, "/");
    await page.getByRole("button", { name: "Open the menu" }).click();
    const menu = page.getByRole("dialog", { name: "Main" });
    await expect(menu).toBeVisible();
    await menu.getByRole("link", { name: "Work" }).click();
    await expect(menu).toBeHidden();
    await expect(page).toHaveURL(/#work$/);
  });
});

test("the carousel moves one card at a time", async ({ page }, info) => {
  await open(page, "/");
  const writing = page.locator("#writing");
  await writing.scrollIntoViewIfNeeded();
  const [start, next] = isPhone(info.project.name) ? ["1 of 6", "2 of 6"] : ["1–3 of 6", "2–4 of 6"];
  await expect(writing.getByText(start)).toBeVisible();
  await writing.getByRole("button", { name: "Next posts" }).click();
  await expect(writing.getByText(next)).toBeVisible();
});

test("the navigation marks the section in view", async ({ page }, info) => {
  test.skip(isPhone(info.project.name), "the phone pill has no section links");
  await open(page, "/");
  await page.locator("#education").evaluate((el) => el.scrollIntoView({ block: "center" }));
  await expect(page.locator("header").getByRole("link", { name: "Education" })).toHaveAttribute(
    "aria-current",
    "location",
  );
});

test.describe("splash screen", () => {
  test("shows on the first visit and then hides", async ({ browser, baseURL }) => {
    const page = await browser.newPage({ baseURL, reducedMotion: "no-preference" });
    await page.goto("/");
    const splash = page.locator(".splash");
    await expect(splash).toBeVisible();
    await expect(splash).toBeHidden({ timeout: 5_000 });
    await page.reload();
    await expect(splash).toBeHidden();
    await page.close();
  });

  test("never shows with reduced motion", async ({ browser, baseURL }) => {
    const page = await browser.newPage({ baseURL, reducedMotion: "reduce" });
    await page.goto("/");
    await expect(page.locator(".splash")).toBeHidden();
    await page.close();
  });
});

test("the page works without JavaScript", async ({ browser, baseURL }) => {
  const page = await browser.newPage({ baseURL, javaScriptEnabled: false });
  await page.goto("/pt");
  await expect(page.locator("h1")).toContainText("Acelero");
  // The splash hides itself with CSS alone.
  await expect(page.locator(".splash")).toBeHidden({ timeout: 5_000 });
  // The language switch is a plain link.
  await page.locator("footer").getByRole("link", { name: "English" }).click();
  await expect(page).toHaveURL(/\/en$/);
  await expect(page.locator("h1")).toContainText("I make slow");
  await page.close();
});
