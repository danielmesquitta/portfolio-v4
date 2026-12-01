# Design handoff

The design lives in the Penpot file **Portfolio V4** (see `penpot/README.md` to run Penpot).
This folder holds what the code needs from it, so you can work on the site without Penpot
running.

- `tokens.json`: every design token, exported from the file's token library.

## Pages of the Penpot file

| Penpot page    | What it holds                                                     |
| -------------- | ----------------------------------------------------------------- |
| `Foundations`  | Colors, type, spacing, radius, and the 1440 and 390 grids.        |
| `Components`   | The component sheets: base (Rust/UI) and site components.         |
| `Desktop 1440` | The `Home` board, the overlays, the 404 page, and `Motion notes`. |
| `Phone 390`    | The same at 390 wide, plus Portuguese and Spanish check boards.   |

## Tokens in the code

`style/tailwind.css` copies the tokens:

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

## Sections and components

| Penpot board           | Code                                   | Components                                   |
| ---------------------- | -------------------------------------- | -------------------------------------------- |
| Navigation (in Hero)   | `src/components/site/nav.rs`           | `NavPill`, `LangSwitch`, Rust/UI `Kbd`       |
| Hero                   | `src/sections/hero.rs`                 | `Section`, `button_class`                    |
| What I believe         | `src/sections/belief.rs`               | `SectionLabel`, `CountUp`                    |
| Who I am               | `src/sections/about.rs`                | `Tile`, `TagList` (Rust/UI `Badge`)          |
| Work                   | `src/sections/work.rs`                 | `WorkCard` (Rust/UI `Card`)                  |
| How I think            | `src/sections/principles.rs`           | `SectionLabel`                               |
| Education              | `src/sections/education.rs`            | `EducationRow`                               |
| Writing                | `src/sections/writing.rs`              | `PostCard`, carousel controls                |
| Contact, Footer        | `src/sections/contact.rs`              | `LangSwitch`                                 |
| Quick menu             | `src/overlays/quick_menu.rs`           | `Modal`, Rust/UI `Kbd`, `Separator`          |
| Terminal               | `src/overlays/terminal.rs`             | `Modal`, Rust/UI `Separator`                 |
| Ask AI                 | `src/overlays/ask_ai.rs`, `src/ask.rs` | `Modal`, Rust/UI `Separator`                 |
| Ask AI button          | `src/overlays/ask_ai.rs` (`AskAiButton`) | `Icon`                                     |
| Phone menu             | `src/overlays/phone_menu.rs`           | `Modal`, `LangSwitch`                        |
| Splash                 | `src/overlays/mod.rs` (`Splash`)       | CSS only (`.splash` in `style/tailwind.css`) |
| 404 page               | `src/pages.rs` (`NotFoundPage`)        | `button_class`                               |

The icons are Lucide icons, inlined in `src/components/site/icon.rs`.

## Rust/UI files changed for this design

`make add` (`ui add`) copies these files and can overwrite them. After an update, apply
these changes again:

- `src/components/ui/button.rs`: type classes moved from `base` into the sizes; new variants
  `Line` and `Plain`; new sizes `Pill`, `PillSm`, `Round`, and `RoundSm`.
- `src/components/ui/badge.rs`: `font-semibold rounded-md` moved from `base` into the sizes;
  new variant and size `Tag`.
- `src/components/ui/kbd.rs`: border, 24 px height, and the `type-caption` style.

## Motion

The `Motion notes` board describes each animation. All of them sit in
`@media (prefers-reduced-motion: no-preference)` in `style/tailwind.css`, except the number
count-up (`src/components/site/count_up.rs`), which checks the same setting in Rust.

| Motion                                | Where                                                     |
| ------------------------------------- | --------------------------------------------------------- |
| Splash counter and bar, once a session | `.splash*` in CSS, plus the inline script in `src/app.rs` |
| Hero bars and their numbers           | `.bar-grow` and `.css-count` in CSS                       |
| Numbers count up when in view         | `CountUp`                                                 |
| Work deck pins; covered cards shrink  | `lg:motion-safe:sticky` and `.deck-card` in CSS           |
| Navigation link of the section in view | `Section` reports itself to `ActiveSection`              |
| Overlays fade in; Ask AI slides in    | `dialog.overlay*` in CSS                                  |

## Content gaps

The design has three placeholders that no source could fill. The site leaves them out:

- **Sword Health, "Problem"**: no row. Add a `problem` key under `work.sword` in the three
  files in `locales/`, then set `problem: Some(text!(i18n, work.sword.problem))` in
  `src/sections/work.rs`.
- **Sword Health, a number for the outcome**: the outcome line has no number. Edit
  `work.sword.outcome` in `locales/`.
- **Flow Lab, stack badges**: no badges. Add names to `FLOWLAB_STACK` in `src/data.rs`.
