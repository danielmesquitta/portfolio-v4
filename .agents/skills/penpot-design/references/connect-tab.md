# Connect a browser tab to Penpot

Penpot's MCP server does not edit the file itself. It sends each call to a browser tab that
has the design file open, and the tab runs it. So the tools work only while one tab has the
file open and is connected. Without a tab, every call fails with "No Penpot instance
connected".

You open that tab yourself, in your own browser tool. Do not ask the user to open it.

`penpot.py` below is `scripts/penpot.py` in this skill.

## Steps

1. **Get the URL.** `penpot.py status` prints the workspace URL of the design file. Penpot
   must be running first (`penpot.py up`).

2. **Open the URL in a tab of your own**, in the background if your tool allows it, so the
   user's screen does not change.
   - T3 Code: `preview_open` with `open: false`. Remember the `tabId`.
   - Another harness: its browser tool.
   - No browser tool at all (for example a headless run): use `scripts/headless_tab.cjs`.
     It does steps 2 to 5 alone. See "Without a browser tool" below.

3. **Wait about 5 seconds, then read the page.** This JavaScript tells you what the tab shows:

   ```js
   ({
     login: !!document.querySelector('input[type=password]'),
     mcpButton: !!document.querySelector('[data-testid="mcp-btn"]'),
     title: document.title,
   })
   ```

   - `mcpButton: true`: the file is open. Go to step 5.
   - `login: true`: the tab is logged out. Go to step 4.
   - Both false: the page is still loading. Wait and read again.

4. **Log in, if the login form shows.** Run `penpot.py login-js`. It logs in with the account
   in `penpot/.env` and prints one line of JavaScript. Run that line in the tab. It sets the
   session cookie and reloads the page, which then opens the file. The password itself never
   passes through your messages.

   If the script says the login keys are missing, ask the user for the Penpot password with
   a secret prompt (T3 Code: `request_secret`), never in plain chat. Then add
   `PENPOT_LOGIN_EMAIL` and `PENPOT_LOGIN_PASSWORD='...'` to `penpot/.env`, so the next
   session does not need to ask.

5. **Check the connection.** A tab normally connects by itself when the file opens. Run
   `penpot.py status` again. "MCP tab: connected" means you are done.

   If it is still not connected, click the `MCP` button in the top toolbar
   (`[data-testid="mcp-btn"]`) and read the small menu that opens (`ul[role=menu]`):

   | The menu shows  | Meaning                                  | Do                       |
   | --------------- | ---------------------------------------- | ------------------------ |
   | `MCP connected` | This tab holds the connection.           | Nothing. Close the menu. |
   | `Connect here`  | Another tab holds the connection.        | Click it. See the note.  |
   | `Connect`       | No tab holds the connection.             | Click it.                |

   The Penpot UI can change between versions. If the button or the menu looks different,
   read the page and find the control that connects the MCP server.

6. **Keep the tab open until the work ends.** Close it when you finish, unless the user
   wants to keep it.

## Without a browser tool

`scripts/headless_tab.cjs` opens the file in a hidden Chromium, logs in, connects, and keeps
the tab awake. It needs Node and the npm package `playwright-core`. Run it in the
background, and stop the process when the work ends:

```sh
cd <scratch> && npm install playwright-core
NODE_PATH=<scratch>/node_modules node .agents/skills/penpot-design/scripts/headless_tab.cjs
```

Wait for the line `ready: connected` in its output. If it finds no Chromium, run
`make e2e-setup`, which installs the one that the browser tests use.

## Only one tab can be connected

If the user has the file connected in their own browser, `Connect here` takes the connection
away from their tab. That is fine, because the user asked you to do the design work. Say it
in one line, so they know why their tab shows "disconnected".

Do not let two agents edit the file at the same moment. They share the one tab.

## Problems

- **"The Penpot plugin tab appears to be suspended by the browser (no heartbeat)".** The
  browser put the background tab to sleep. Wake it: run any small JavaScript in the tab,
  such as `document.title`, and repeat the call. If it happens again, bring the tab to the
  front (T3 Code: `preview_open` with the same `tabId` and `open: true`).

  If the sleeping tab is not yours (the user's browser, or another session), you cannot wake
  it. Open a tab of your own with the steps above and click `Connect here`. Do not restart
  Penpot's containers for this: a new tab is enough.
- **"No Penpot instance connected"** in the middle of the work. The tab closed, reloaded, or
  lost its login. Do the steps again from step 3.
- **After `make penpot-restore`.** The tab still holds the file from before the restore, and
  it can write that old state back. Close the tab and open a new one before any other call.
  A version restore inside the file (`version.restore()`) does not need this.
- **The menu says `MCP connected`, but every call still fails with "No Penpot instance
  connected".** The MCP key in `penpot/.env` is not the key of this account any more. The
  server gives the same answer for a wrong key and for a missing tab. Create a new key in
  the tab: open **Your account → Integrations → MCP Server**, regenerate the key, put it
  after `PENPOT_MCP_KEY=` in `penpot/.env`, and run `make penpot-mcp`. `penpot.py` reads the
  new key at once. The session's own `penpot` tools see it only in a new session.
- **The login in `penpot/.env` is refused.** The password changed. Ask for the new one with a
  secret prompt and update the file.
