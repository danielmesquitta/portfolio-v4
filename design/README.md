# Design handoff

The design lives in the Penpot file **Portfolio V4**. Penpot runs from `penpot/`, which is a
separate, private git repository: `make penpot-clone` gets it, and `penpot/README.md` says
how to run it. This folder holds what the code needs from the design, so you can work on the
site without Penpot running.

- `tokens.json`: every design token, exported from the file's token library.

## Pages of the Penpot file

| Penpot page    | What it holds                                                     |
| -------------- | ----------------------------------------------------------------- |
| `Foundations`  | Colors, the font pairing, type, spacing, radius, and the 1440 and 390 grids. |
| `Components`   | The component sheets (base Rust/UI, site, and phone) and `Work media`. |
| `Desktop 1440` | The `Home` board, the overlays, the 404 page (with the terminal open, and closed), and `Motion notes`. |
| `Phone 390`    | The same at 390 wide, plus Portuguese and Spanish check boards.   |

The file shows the site in English at 1440×900 and 390×844, with every animation finished.
It was last compared with the site at commit `601e03b`.

A check board shows one phone section in Portuguese or in Spanish, to prove that the longer
text fits. There are eight: `Hero`, `What I believe`, `Writing`, and `Contact`, each as
`<section> (Portuguese check)` and `<section> (Spanish check)`.

The file holds only parts that the site uses. Its 20 icons are the 20 icons in
`site/src/components/site/icon.rs`.

## Tokens in the code

`site/style/tailwind.css` copies the tokens:

- **Colors** use the Rust/UI variable names (`--background`, `--primary`, …). A section with
  class `ground-paper` switches to the `paper-*` colors under the same names, and
  `ground-dark` switches back, for a dark tile inside a white section.
- **Type**: one `type-*` utility per typography token (`type-hero`, `type-display`,
  `type-lead`, …). The display styles grow smoothly from their phone size (390 wide) to
  their desktop size (1440 wide).
- **Spacing and radius** match Tailwind's default 4 px scale and Rust/UI's `--radius`.

## Layout rule

One switch at 1024 px (Tailwind `lg`): the phone layout below, the desktop layout above.
The content column is 1280 px wide at most, with 80 px sides on desktop and 20 px on a phone.

The navigation pill is at the top of a desktop window and at the bottom of a phone, where a
thumb reaches it. On a phone it also holds the Ask AI button, so nothing floats over the text.

Every tap target on a phone is at least 44 px tall. A small text link gets there with the
`tap-area` utility, which makes the tap area larger than the text. The one exception is the
list of page names in the terminal of the 404 page: its rows are 34 px apart, so each name has
a tap area 34 px tall.

## Sections and components

| Penpot board           | Code                                   | Components                                   |
| ---------------------- | -------------------------------------- | -------------------------------------------- |
| Navigation, `BottomBar Phone` | `site/src/components/site/nav.rs`    | `NavPill`, `LangSwitch`, Rust/UI `Kbd`       |
| Hero                   | `site/src/sections/hero.rs`                 | `Section`, `Lines`, `button_class`           |
| What I believe         | `site/src/sections/belief.rs`               | `SectionLabel`, `CountUp`                    |
| Who I am               | `site/src/sections/about.rs`                | `Tile`, `TagList` (Rust/UI `Badge`)          |
| Work                   | `site/src/sections/work.rs`                 | `WorkCard` (Rust/UI `Card`), `Icon`          |
| How I think            | `site/src/sections/principles.rs`           | `SectionLabel`                               |
| Education              | `site/src/sections/education.rs`            | `EducationRow`                               |
| Writing                | `site/src/sections/writing.rs`              | `PostCard`, carousel controls, `SearchBar` (`PostSearch`) |
| Contact, Footer        | `site/src/sections/contact.rs`              | `Lines`, `EmailAddress`, `LangSwitch`        |
| Quick menu             | `site/src/overlays/quick_menu.rs`           | `Modal`, Rust/UI `Kbd`, `Separator`          |
| Terminal               | `site/src/overlays/terminal.rs`             | `Modal`, the window parts in `site/src/components/site/terminal_window.rs`, Rust/UI `Separator` |
| Ask AI                 | `site/src/overlays/ask_ai.rs`, `site/src/logic/ask.rs`, `site/src/server/ask.rs` | `Modal`, Rust/UI `Separator`                 |
| Ask AI button (desktop) | `site/src/overlays/ask_ai.rs` (`AskAiButton`) | `Icon`                                    |
| Phone menu             | `site/src/overlays/phone_menu.rs`           | `Modal`, `LangSwitch`                        |
| Page progress line     | `site/src/pages.rs` (`HomePage`)            | CSS only (`.scroll-progress`)                |
| 404 page               | `site/src/pages.rs` (`NotFoundPage`), `site/src/sections/lost_request.rs` (`LostRequest`, the terminal), `site/src/logic/not_found/` | `GridLines`, `Lines`, `button_class`, the window parts in `site/src/components/site/terminal_window.rs`, Rust/UI `Separator` |

The icons are Lucide icons, inlined in `site/src/components/site/icon.rs`.

`SearchBar` is a component with three states on the site component sheet: `Empty` (the
`Search button` at half opacity), `Filled`, and `Focus`. It holds the `Field` and the `Hint`
line below it. It is 360 px wide on desktop and 350 px on a phone.

## Where Penpot differs from the browser

Penpot cannot do some things that CSS does. In these places the file holds the value that the
browser shows, not the value in the code:

- **Stat numbers** are 115 px on `Desktop 1440`. The `stat` token stays 120 px, and CSS limits
  the number to 38% of its column width (`type-stat` in `site/style/tailwind.css`).
- **Borders.** A CSS border adds to the size of an element, and a Penpot inner stroke does
  not. So `Badge`, `Kbd`, and the outline `Button` have 1 px more padding than the code.
- **Gaps in some badge rows** are 7 px, not 8 px. Penpot rounds the width of a text up to a
  whole pixel, and with 8 px these rows break one badge too early.
- **Fixed heights.** Education rows, the phone stats, the phone bento tiles, and the terminal
  lines have the height that the browser measured, for the same rounding reason.
- **Line breaks.** A large headline is split into one text per line, or per pair of lines on
  a phone, at the places where the browser wraps it. Two phone texts hold a manual line break
  for the same reason: the Sword Health approach text, and the Writing intro in Spanish.
- **Shortcut hint.** The file shows ⌘K. The site shows Ctrl K outside Apple devices.
- **Ask AI.** The board shows a sample conversation.
- **404 page.** The terminal on the board shows the sample address `/projects`. The site
  prints the address that the visitor opened. The board shows the terminal before the
  visitor types: the lines that a command prints (`help`, `ls`, `cd nowhere`) are on no
  board. They use the two line styles of the board. The grey `cd work` is the hint of the
  empty command line, and names the Work page in the language of the page.

After these, positions agree with the browser within about 2 px.

## Work images

Each Work card has one image: a collage of product screens on the company's colour. The
files are `site/public/images/work-{reddit,sword,moss,flowlab}.webp`, 1520×1280 each. That is
twice the desktop image panel (760×640), so the image stays sharp on a dense screen.

The editable collages are on the board `Work media` on the `Components` page, one 760×640
board per company. The cards on `Desktop 1440` and `Phone 390` show a flat copy of each.

The image fills the panel, and the panel crops it (`object-cover` in `WorkCard`). The panel
is 760×640 at most. It is about 513×640 in a 1024 px window and 350×240 on a phone. So keep
the main subject inside the centre 513×521 of the 760×640 board. A narrow window crops the
sides, and a phone crops the top and bottom.

To change an image:

1. Edit the collage on the `Work media` board.
2. Make the flat copy: export the board at scale 2 and upload the result as a new image
   (`board.export({ type: "png", scale: 2 })`, then `penpot.uploadMediaData`).
3. Set that image as the fill of the `Screenshot` rectangle in the company's cards on both
   pages.
4. Save the image to disk with `export_shape` in `fill` mode on a `Screenshot` rectangle.
   Convert it to WebP at quality 82 and replace the file in `site/public/images/`.
5. Update `work.<company>.image_alt` in the three files in `site/locales/` if the picture shows
   something else.

In a work card, `title` is the company name and `meta` is the role and the years. The
terminal's `work` command joins the two into one line.

## Rust/UI files changed for this design

`make add` (`ui add`) copies these files and can overwrite them. After an update, apply
these changes again:

- `site/src/components/ui/button.rs`: type classes moved from `base` into the sizes; new variants
  `Line` and `Plain`; new sizes `Pill`, `PillSm`, `Round`, and `RoundSm`. The focus classes
  (`outline-none` and the three `focus-visible:` ring classes) are removed from `base`, so a
  button gets the same solid 2 px outline as every other control (`:focus-visible` in
  `site/style/tailwind.css`). The ring was at half opacity and hard to see.
- `site/src/components/ui/badge.rs`: `font-semibold rounded-md` moved from `base` into the sizes;
  new variant and size `Tag`.
- `site/src/components/ui/kbd.rs`: border, 24 px height, and the `type-caption` style.

## Motion

The `Motion notes` board describes each animation. All of them sit in
`@media (prefers-reduced-motion: no-preference)` in `site/style/tailwind.css`, except the number
count-up (`site/src/components/site/count_up.rs`), which checks the same setting in Rust.

One style for the whole site: short moves (about 12 px), one easing curve
(`--ease-out-quart`), and shapes that grow from the left like the hero bars. The times are the
tokens `--motion-fast` (150 ms), `--motion` (500 ms), `--motion-slow` (900 ms), and `--stagger`
(60 ms between neighbors).

**Page load.** CSS only, so it runs before the WebAssembly file loads.

| Motion                                 | Where                                                     |
| -------------------------------------- | --------------------------------------------------------- |
| Hero headline lines rise from a mask   | `Lines` in `layout.rs`, `.intro-lines` in CSS             |
| Tagline, buttons, chart, Ask AI button rise in order | `.intro` with `--i` in CSS                  |
| Hero bars and their numbers            | `.bar-grow` and `.css-count` in CSS                       |
| 404 page: the headline, text, buttons, terminal, and grid lines enter like the hero | `.intro-lines`, `.intro`, and `.intro-grid` in `NotFoundContent` in `pages.rs` |

**Scroll.** An element with `use:reveal` (`site/src/components/site/reveal.rs`) gets
`data-reveal="in"` the first time it enters the window, and plays once. The class says how:

| Motion                                 | Where                                                     |
| -------------------------------------- | --------------------------------------------------------- |
| Headings, tiles, rows, cards fade and rise | `.rise`                                               |
| Rules above stats, principles, and education rows grow from the left | `.rule-draw`                |
| The five grid lines of a section draw from the top | `.grid-line` in `GridLines`                   |
| Contact headline and footer wordmark rise from a mask | `.line` and `.line-inner`                  |
| Work card image settles from 104 %     | `.zoom` in `WorkCard`                                     |
| Numbers count up when in view          | `CountUp`                                                 |
| Work deck pins; covered cards shrink, in a window 768 px tall or more | `lg:tall:motion-safe:sticky` and `.deck-card` in CSS |
| Page progress line on the top edge of the window | `.scroll-progress` in CSS (scroll-driven)       |

An element already in view when the page becomes interactive gets `data-reveal="seen"` and does
not animate. Without JavaScript the attribute is never set, so nothing hides.

**Interaction.**

| Motion                                 | Where                                                     |
| -------------------------------------- | --------------------------------------------------------- |
| Navigation link of the section in view | `Section` reports itself to `ActiveSection`               |
| Blue square slides under that link     | `.nav-marker`, placed by `NavPill` in `nav.rs`            |
| Phone pill slides away on a scroll down and returns on a scroll up | `BarScroll` in `site/src/logic/nav/bar_scroll.rs`, `data-hidden` in `nav.rs` |
| Shortcut hint: ⌘K on Apple devices, Ctrl K elsewhere | `BOOT_SCRIPT` in `site/src/app.rs`, `.shortcut-apple` in CSS, `ShortcutHint` in `nav.rs` |
| Overlays fade in; Ask AI slides in     | `dialog.overlay*` in CSS                                  |
| Overlays leave the same way            | `dialog.overlay:not([open])` in CSS, where the browser supports `overlay` |
| Language switch fades the old text into the new | `switch_locale` in `site/src/logic/locale.rs` (view transition) |
| Arrows move, education rows shift, footer links underline under the pointer | Tailwind classes in `cards.rs`, `.link-grow` |
| A course row is one link to its certificate | `after:inset-0` on the link in `EducationRow` |
| The image panel of a work card is one link to the company; under the pointer its arrow button turns blue and the image grows to 102 % | `WorkCard` in `cards.rs`, links in `site/src/logic/data.rs` |
| Copy button in Contact shows "Email address copied" for 2 s | `EmailAddress` in `contact.rs` |
| The search bar in Writing opens LinkedIn's search for Daniel's posts in a new tab. A hint line under it says to search by keyword | `PostSearch` in `writing.rs`, `linkedin_search_url` in `site/src/logic/writing/search.rs`, address in `site/src/logic/data.rs` |
| The round Send and Search buttons are disabled while their field is empty (`Send button` and `Search button` in Penpot, at half opacity) | `ROUND_SUBMIT` in `button.rs`, `Composer` in `ask_ai.rs`, `PostSearch` in `writing.rs` |
| 404 page: the terminal prints the address that the visitor opened, once the page is interactive | `FirstLines` in `site/src/sections/lost_request.rs`, `typed_path` in `site/src/logic/not_found/typed_path.rs` |
| 404 page: a link to a section (in the terminal, the navigation pill, or the phone menu) loads the home page, and the browser scrolls to that section | `section_link_rel` in `layout.rs` |
| 404 page: the terminal takes commands. A page name, or `cd` and a page name, opens that section, and the command stays in the command line while the page loads; `ls`, `cat reason.txt`, `help`, and `clear` print or remove lines | `Session::submit` in `lost_request.rs`, `run` in `site/src/logic/not_found/commands.rs` |
| 404 page, desktop: the command line has the keyboard focus when the page loads. The terminal floats above the page with no dark layer: the title bar drags it, and the edges and corners resize it | `LostRequest` in `lost_request.rs`, `Host::Page` in `terminal_window.rs`, `Anchor::TopLeft` in `site/src/logic/terminal/window.rs` |
| 404 page, desktop: the close button and `exit` hide the terminal with the fade of an overlay. "Open terminal" shows it again from its first lines, place, and size: a button that shows only while the terminal is closed (board `404 page / Terminal closed`), or the item of the quick menu | `.page-window` in CSS, `PageTerminal` in `terminal_window.rs`, `NotFoundContent` in `pages.rs`, `QuickMenu` in `quick_menu.rs` |
| 404 page, phone: the terminal is a block of the page and cannot move or close. `exit` starts it again from its first lines | `Host::Page` in `terminal_window.rs`, `Session::submit` in `lost_request.rs` |
| Ask AI: messages rise in, thinking dots pulse | `.msg-in` and `.dots` in CSS                       |
| Terminal: new lines fade in            | `.line-in` in CSS                                         |
| Terminal: the title bar drags the window | `Drag` in `site/src/logic/terminal/window.rs`, `TitleBar` in `site/src/components/site/terminal_window.rs`, `offset` on `Modal` |
| Terminal: the edges and corners resize the window, and a grip marks the bottom-right corner | `Resize` in `site/src/logic/terminal/window.rs`, `ResizeHandles` and `grip` in `site/src/components/site/terminal_window.rs` |

## Content gaps

One placeholder from the design remains open because no source provides a confirmed number:

- **Sword Health, a number for the outcome**: the outcome line has no metric. Edit
  `work.sword.outcome` in `site/locales/` once one is confirmed.
