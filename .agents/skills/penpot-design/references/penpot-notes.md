# Notes on editing this Penpot file

Lessons from earlier sessions on the file `Portfolio V4`. Read this before your first edit.
The general rules of the plugin API are in Penpot's own overview: call the
`high_level_overview` tool once per session, and `penpot_api_info` for one type.

`penpot.py` below is `scripts/penpot.py` in this skill.

## Find things

- `penpot.py boards --sections` lists each page, its boards, and the sections of each board,
  with their ids. `design/README.md` says which code file belongs to each board.
- `penpotUtils.getPageByName("Desktop 1440")` returns a page. You can read its shapes without
  opening it. Open it (`await penpot.openPage(page)`) before you create or change a shape
  on it. A new shape goes to the open page, and a change to a shape of another page fails
  with "Cannot modify a page that is not currently active". So do all the work of one page,
  then open the next.
- `penpotUtils.findShape(s => s.name === "Contact", parent)` finds a shape by a test.
- `storage` keeps values and helper functions between calls. Save ids there
  (`storage.heroId = hero.id`), not shape objects, when the page may change between calls.
- With `penpot.py`, write code of more than a few lines to a file in your scratch folder and
  run `penpot.py exec --file edit.js`. Long code inside a shell command is hard to quote,
  and some harnesses refuse it.

## Components

- A section on `Desktop 1440` or `Phone 390` is mostly made of **copies** of components. The
  **main** of each component is on the `Components` page, in one of the sheets.
- You cannot add, remove, or move a child inside a copy. Penpot answers "Cannot change the
  structure of a component copy". Change the main on the `Components` page, and every copy
  follows.
- You can change the text, the fills, and the visibility of a child inside a copy. Do this
  for content, such as a card title.
- A variant container accepts only main components: "Only main instances can be added to a
  variant container".
- For a new part that appears more than once, make a component and place copies. For a
  one-time part, a plain board is enough.

## Tokens

- The file has a token library. `design/tokens.json` is its export, and
  `site/style/tailwind.css` holds the same values.
- Find a token with `penpotUtils.findTokenByName("primary")`. Apply it with
  `shape.applyToken(token, ["fill"])`. Other targets are `"strokeColor"`, `"typography"`, and
  the four `"borderRadius..."` corners.
- Set the plain value too, before the token:
  `shape.fills = [{ fillColor: "#000000", fillOpacity: 1 }]`. Write hex colors in capitals.
- Use a token for every color, type style, radius, and spacing value. A plain value that no
  token holds will be missing from `tokens.json`, and the code will have no name for it.
- If the design needs a new token, add it to the library, and write the same token to
  `design/tokens.json` and `site/style/tailwind.css` in the code step.

## Text and layout

- Create a text with `penpot.createText("...")`, then set `growType = "auto-width"` or give
  it a width.
- After a change, `await penpot.waitForLayoutUpdate()` before you read sizes or positions.
  If it fails with "waitForLayoutUpdate timeout", nothing was waiting: catch the error and
  read the values.
- `width` and `height` are read-only: use `shape.resize(w, h)`. Position a child with
  `penpotUtils.setParentXY(shape, x, y)`.
- The file holds some values that differ from the code on purpose, because Penpot rounds
  text widths and draws borders inside the shape. `design/README.md` lists them under "Where
  Penpot differs from the browser". Keep those differences. Do not "fix" them.
- A large headline is one text per line. If you change its words, split the lines where the
  browser will wrap them.

## Images

- The plugin code runs in the browser tab and cannot read files on disk. `fetch` to another
  address fails too.
- To add an image from the web, use `penpot.uploadMediaUrl(name, publicUrl)`.
- To make a flat copy of a board, export it inside the plugin
  (`await board.export({ type: "png", scale: 2 })`) and pass the bytes to
  `penpot.uploadMediaData(name, bytes, "image/png")`. `design/README.md`, "Work images",
  has the full steps.

## Exports for screenshots

- Export one board or one section at a time. The `Home` boards are over 10,000 px tall, and
  an export of a whole page (`page`) can run out of time.
- `penpot.py export "Desktop 1440 > Home > Hero" out.png` finds the shape by its names and
  writes the file. With the session's own `export_shape` tool, pass the shape id. Claude Code
  saves the result to a file and prints its path. Copy that file to a name that ends in
  `.png` before you show it.
- An export fails with "Cannot read properties of null (reading 'export')" when the id does
  not exist any more, for example after you replaced the shape. Look the shape up again.

## Versions

- `await penpot.currentFile.saveVersion("label")` saves a version of the file.
- `(await penpot.currentFile.findVersions()).find(v => v.label === "label").restore()` puts
  the whole file back to that version. The tab reconnects by itself after a few seconds.
- The labels in this file say what changed and when, such as
  `Ask AI: 520 px panel and round Send button (2026-12-01)`.

## Options boards

When the user's request leaves the look open, draw two or three options next to each other
on a temporary board, such as `WorkCard link / Options`, and let the user choose. Remove the
options board after the choice, so the file holds only what the site uses.
