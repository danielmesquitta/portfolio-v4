// Open the Penpot design file in a headless browser tab and keep it connected.
//
// Use this only when your harness has no browser tool. Penpot's MCP server
// needs one tab with the file open (see references/connect-tab.md). This script
// is that tab: it logs in if needed, connects the MCP server, and stays awake
// until you stop the process.
//
// It needs Node, the npm package `playwright-core`, and a Chromium. Run it in
// the background, from a scratch folder:
//
//   cd <scratch> && npm install playwright-core
//   NODE_PATH=<scratch>/node_modules node <skill>/scripts/headless_tab.cjs
//
// It prints "ready: connected" when the Penpot tools work. Stop the process
// when the design work ends.
//
// Chromium: PENPOT_CHROME, or the newest one that Playwright installed in
// ~/.cache/ms-playwright (`make e2e-setup` installs it), or the Chrome of the
// system.

const { execFileSync } = require("child_process");
const fs = require("fs");
const path = require("path");

const PENPOT_PY = path.join(__dirname, "penpot.py");
const log = (text) => console.log(new Date().toISOString().slice(11, 19), text);

function fail(text) {
  console.error("error: " + text);
  process.exit(1);
}

function loadPlaywright() {
  try {
    return require("playwright-core");
  } catch {
    fail(
      "the npm package 'playwright-core' is not installed. Run 'npm install playwright-core' " +
        "in a scratch folder and set NODE_PATH to its node_modules folder.",
    );
  }
}

function findChrome() {
  if (process.env.PENPOT_CHROME) return process.env.PENPOT_CHROME;
  const cache = path.join(process.env.HOME || "", ".cache", "ms-playwright");
  if (fs.existsSync(cache)) {
    // "chromium-1255" sorts after "chromium-1200", so the last one is the newest.
    const builds = fs.readdirSync(cache).filter((name) => /^chromium-\d+$/.test(name)).sort();
    for (const build of builds.reverse()) {
      for (const dir of fs.readdirSync(path.join(cache, build))) {
        const chrome = path.join(cache, build, dir, "chrome");
        if (fs.existsSync(chrome)) return chrome;
      }
    }
  }
  for (const chrome of ["/usr/bin/google-chrome", "/usr/bin/chromium", "/usr/bin/chromium-browser"]) {
    if (fs.existsSync(chrome)) return chrome;
  }
  fail("no Chromium found. Run 'make e2e-setup', or set PENPOT_CHROME to a Chrome program.");
}

// Runs penpot.py and returns its output and exit code. Exit code 3 means
// "Penpot is up, but no tab is connected", which is normal before this tab opens.
function penpot(args) {
  try {
    return { code: 0, out: execFileSync(PENPOT_PY, args, { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }) };
  } catch (error) {
    return { code: error.status, out: String(error.stdout || "") + String(error.stderr || "") };
  }
}

function workspaceUrl() {
  const status = penpot(["status"]);
  const match = status.out.match(/Workspace URL[^\n]*?(http:\/\/\S+)/);
  if (!match) fail("penpot.py status gave no workspace URL. Run 'penpot.py up' first.\n" + status.out);
  return match[1];
}

const pageState = () => ({
  login: !!document.querySelector("input[type=password]"),
  mcpButton: !!document.querySelector('[data-testid="mcp-btn"]'),
});

(async () => {
  const { chromium } = loadPlaywright();
  const url = workspaceUrl();
  const browser = await chromium.launch({
    executablePath: findChrome(),
    headless: true,
    args: [
      // A headless tab counts as "in the background". Without these two flags
      // the browser slows its timers, and Penpot reports the tab as suspended.
      "--disable-background-timer-throttling",
      "--disable-renderer-backgrounding",
      // Penpot draws with WebGL, and an export needs it. A headless browser has
      // no graphics card, so it must draw in software.
      "--use-angle=swiftshader",
      "--enable-unsafe-swiftshader",
      "--ignore-gpu-blocklist",
      "--enable-webgl",
    ],
  });
  const stop = async () => {
    await browser.close().catch(() => {});
    process.exit(0);
  };
  process.on("SIGTERM", stop);
  process.on("SIGINT", stop);

  const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
  await page.goto(url);

  // Wait for the file to open. Log in once if the login form shows.
  let state = {};
  let loggedIn = false;
  for (let attempt = 0; attempt < 30 && !state.mcpButton; attempt++) {
    await page.waitForTimeout(2000);
    state = await page.evaluate(pageState).catch(() => ({}));
    if (state.login && !loggedIn) {
      const login = penpot(["login-js"]);
      if (login.code !== 0) fail(login.out.trim());
      // The script sets the session cookie and reloads the page.
      await page.evaluate(login.out.trim()).catch(() => {});
      loggedIn = true;
      log("logged in");
      await page.waitForTimeout(3000);
      await page.goto(url);
    }
  }
  if (!state.mcpButton) {
    await browser.close();
    fail("the design file did not open in 60 seconds. Is Penpot running, and is the login in penpot/.env right?");
  }
  log("the file is open");

  // A tab normally connects by itself. If not, use the MCP menu.
  for (let attempt = 0; attempt < 6; attempt++) {
    await page.waitForTimeout(4000);
    if (penpot(["status"]).code === 0) {
      log("ready: connected");
      break;
    }
    await page.click('[data-testid="mcp-btn"]');
    await page.waitForTimeout(800);
    const connect = page.locator("ul[role=menu] [role=menuitem]", { hasText: /^Connect( here)?$/ });
    if (await connect.count()) {
      await connect.first().click();
      log("clicked Connect in the MCP menu");
    } else {
      await page.keyboard.press("Escape");
    }
    if (attempt === 5) log("NOT connected. See 'Problems' in references/connect-tab.md.");
  }

  // Keep the process alive, and touch the page so the browser never idles it.
  setInterval(() => page.evaluate(() => document.title).catch(() => {}), 20000);
})();
