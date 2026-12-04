---
name: penpot-design
description: Design-first workflow for this portfolio. Make every visible change in the Penpot file first, show before and after screenshots, get the user's approval, and only then write the code. Use this skill for every request that touches the design or the frontend, such as UI, layout, styles, colors, type, spacing, components, sections, pages, animations, text on the site, Leptos or Tailwind code under site/, the design/ folder, tokens, or the Penpot file. Use it even when the user does not mention Penpot or design, and even for a small change. It also starts Penpot and connects its MCP server without the user's help.
---

# Penpot design

The Penpot file **Portfolio V4** is the source of truth for how this site looks. This skill
keeps the file and the code equal, in this order: Penpot first, then the user's approval,
then code.

The order matters for two reasons. A change in Penpot takes minutes and is cheap to throw
away, and a change in Rust and CSS is not, so the user should approve a picture before any
code exists. And if the code changes first, the Penpot file is wrong from that moment, and
nobody goes back to fix it.

`penpot.py` below means `scripts/penpot.py` in this skill's folder. Run `penpot.py --help`
for its commands.

## Do the work yourself before you ask the user

The user wants to give a request and get a result. Before you ask them to do anything
(start a program, open a tab, click a button, log in, look something up), try to do it
yourself, in this order:

1. the Penpot MCP tools, or `penpot.py`;
2. your browser tool;
3. the shell.

Ask only when all three fail, and then ask for the smallest thing that unblocks you. Say
what you tried. The two questions that are always the user's are the approval in step 7 and
a choice between design options.

## The steps

### 1. Does the change show?

Decide whether a visitor of the site can see the result of the request.

- **Yes** (layout, color, type, spacing, an image, an icon, a new section or component, text
  that changes, an animation): continue with step 2.
- **No** (a bug fix in logic, a refactor, a rename, tests, build or deploy settings): tell
  the user in one line that you skip Penpot and why, then go to step 8.
- **Not sure**: treat it as yes. A wrong "no" lets the file and the site drift apart.

If the user says to skip Penpot for this request, do so, and say in your final report that
the Penpot file is now behind the site.

If the request changes only the Penpot file (no code), do steps 2 to 7 and then step 10.

### 2. Get Penpot ready

```sh
.agents/skills/penpot-design/scripts/penpot.py up
```

This starts Docker and Penpot if they are down, waits until Penpot answers, and prints the
status. It is safe to run when everything is already up.

Then pick how you call Penpot. If your session has the Penpot MCP tools (`execute_code`,
`export_shape`, `high_level_overview`, `penpot_api_info`), use them. A session that started
while Penpot was down has none, and you cannot reload them. In that case use `penpot.py`,
which calls the same server: `penpot.py exec`, `penpot.py export`, `penpot.py call`. Do not
ask the user to restart the session.

If the status says **"MCP tab: NOT connected"**, read `references/connect-tab.md` and follow
it. You open and connect the tab yourself, in your own browser tool, or with
`scripts/headless_tab.cjs` if you have no browser tool. Keep that tab open until the work
ends.

### 3. Save a restore point

```sh
make penpot-backup
```

Then save a version inside the file, so you can undo only this change later:

```js
await penpot.currentFile.saveVersion("Before: <the change> (<today's date>)");
```

The backup protects all Penpot data. The version is the quick way back if the user drops
the change in step 7.

### 4. Read the design context

- `design/README.md`: the pages of the file, the table that maps each board to its code
  file, and the list "Where Penpot differs from the browser".
- `references/penpot-notes.md`: lessons from earlier sessions on this file. Read it before
  your first edit. It saves many failed calls.
- If the change adds new UI or reshapes a section, load the `frontend-design` skill for the
  visual direction. Stay inside the existing tokens and components unless the user asks for
  a new look.

### 5. Save the "before" images

Export each board or section that you will change, on both `Desktop 1440` and `Phone 390`,
into a scratch folder:

```sh
penpot.py export "Desktop 1440 > Home > Hero" <scratch>/before-hero-desktop.png
penpot.py export "Phone 390 > Home > Hero" <scratch>/before-hero-phone.png
```

`penpot.py boards --sections` lists the names. Take these now: after the edit, the old
state is gone.

### 6. Make the change in Penpot

- Change **both** `Desktop 1440` and `Phone 390`. The site has one layout switch at 1024 px,
  and the file shows both sides of it.
- Change a component on the `Components` page, in its main. The copies in the sections
  follow.
- Use the tokens for colors, type, radius, and spacing.
- If text gets longer or shorter in a section that has a Portuguese or Spanish check board,
  update that check board too. If motion changes, update the `Motion notes` board.
- Make the change on the real boards, so the images in step 7 show the file as it will be.
  The user approves what they see, and after the approval only code should follow.
- If the request leaves the look open, put the option you recommend on the real boards and
  draw one or two other options on a temporary board, such as `Hero / Options`. Let the user
  choose in step 7, and remove the temporary board after the choice.

### 7. Show the user and get approval

1. Export the "after" images of the same boards.
2. Look at them yourself first. Fix what is wrong (text that overlaps, a broken alignment,
   a wrong color) before the user sees it.
3. Show the before and after images **in your reply**, so the user sees them without opening
   Penpot. Use the way your harness shows a local image; in most, that is a Markdown image
   with the absolute path: `![Hero, desktop, after](/abs/path/after-hero-desktop.png)`. Put
   each before next to its after, and label them.
4. Add a short list of what changed, and anything you decided that the user did not ask for.
5. Ask for approval with your harness's question tool. Offer three answers: **approve**,
   **change something**, **drop the change**.

Do not edit any file of the site before the user approves. This is the reason the skill
exists. A reply such as "looks good, but make the gap smaller" is not an approval: make the
change, show the new images, and ask again.

- **Change something:** go back to step 6.
- **Drop the change:** restore the version from step 3 (see "Versions" in
  `references/penpot-notes.md`), check with one export that the board is back, and stop.

### 8. Write the code

Make the site match the approved boards. `design/README.md` says which file holds each
board. If a token changed or is new, update `design/tokens.json` and
`site/style/tailwind.css` together. Follow the project's own rules for code, tests, and
checks (`make check`).

If something cannot be built as drawn, stop and tell the user. Do not change the design in
code only. Fix it in Penpot first and show it again.

### 9. Compare the site with Penpot

Start the site (`make serve`, at `http://127.0.0.1:3000`) and take screenshots of the changed
parts at 1440×900 and 390×844 with your browser tool. Compare them with the "after" images
from Penpot. Positions should agree within about 2 px, except for the known differences in
`design/README.md`. Fix the code where it differs, or fix Penpot if the browser showed that
the design was wrong, and tell the user which one you changed.

### 10. Finish

1. Update `design/README.md` if the change touched anything it describes: a board, a
   component, a token rule, a motion, or a new difference between Penpot and the browser.
2. Save a version in the file with a label that says what changed, such as
   `Hero: larger buttons on the phone (2026-12-04)`.
3. Save and send the backup:

   ```sh
   make penpot-backup
   make penpot-push
   ```

4. Close the browser tab that you opened, and stop the dev server.
5. Report: what changed in Penpot, what changed in the code, and the result of the
   comparison. Show the final site screenshots next to the Penpot images.

## If something fails

- **A Penpot call fails with "No Penpot instance connected" or "tab appears to be
  suspended".** See "Problems" in `references/connect-tab.md`.
- **Docker or Penpot does not start.** `penpot.py up` prints the reason. `make penpot-logs`
  shows the Penpot logs. Try to fix the cause before you ask the user.
- **`make penpot-backup` fails.** Do not edit the file without a restore point. Read the
  error first; the common cause is that `penpot/` is not on its `main` branch.
