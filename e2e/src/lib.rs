//! Helpers for the browser tests in `tests/site.rs`.
//!
//! `make e2e` (`cargo leptos end-to-end`) builds the site, starts the server, and
//! then runs `cargo test` in this crate. Each test starts its own [`Session`]:
//! a Playwright driver, a Chromium, and one page with the settings of a [`Device`].
//!
//! The [`openai`] module is a local stand-in for the `OpenAI` API, so the Ask AI
//! test spends no money.

pub mod openai;

use std::time::Duration;

use playwright_rs::{Browser, BrowserContextOptions, Page, Playwright, Result, Viewport, expect};

/// Address of the site when `BASE_URL` is not set. It matches `site-addr` in the
/// root `Cargo.toml`.
const DEFAULT_BASE_URL: &str = "http://127.0.0.1:3000";

/// How long [`Session::open`] waits for the WebAssembly to hydrate the page. A
/// debug build is slow to load, so this is longer than the 5 s of an assertion.
const HYDRATION_TIMEOUT: Duration = Duration::from_secs(30);

/// The screen a test runs on. Every test runs once on each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Device {
    /// Chrome on a 1440×900 desktop screen.
    Desktop,
    /// A Pixel 7 phone, with a 390×844 screen and touch.
    Phone,
}

impl Device {
    /// True for the phone, which has the phone menu and no quick menu.
    pub fn is_phone(self) -> bool {
        self == Self::Phone
    }

    /// Name of the Playwright device preset that gives the user agent, the
    /// pixel ratio, and the touch and mobile flags.
    fn preset(self) -> &'static str {
        match self {
            Self::Desktop => "Desktop Chrome",
            Self::Phone => "Pixel 7",
        }
    }

    fn viewport(self) -> Viewport {
        let (width, height) = match self {
            Self::Desktop => (1440, 900),
            Self::Phone => (390, 844),
        };
        Viewport { width, height }
    }
}

/// Whether the browser asks the page to reduce motion.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Motion {
    /// The browser default: animations run.
    #[default]
    NoPreference,
    /// `prefers-reduced-motion: reduce`.
    Reduce,
}

/// Whether the page runs JavaScript.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Javascript {
    /// JavaScript runs, so the WebAssembly can hydrate the page.
    #[default]
    Enabled,
    /// The page stays as the server rendered it.
    Disabled,
}

/// Whether the splash screen shows on the first page load.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Splash {
    /// Hide the splash screen. An inline script hides it when the `splash`
    /// session flag is set, so the session sets that flag before each load.
    #[default]
    Skip,
    /// Show the splash screen, as on a real first visit.
    Show,
}

/// Settings for one [`Session`] on top of its [`Device`].
#[derive(Debug, Clone, Default)]
pub struct Settings {
    locale: Option<String>,
    motion: Motion,
    javascript: Javascript,
    splash: Splash,
}

impl Settings {
    /// The browser language, such as `pt-BR`. Unset, Chromium uses `en-US`.
    #[must_use]
    pub fn locale(mut self, locale: &str) -> Self {
        self.locale = Some(locale.to_owned());
        self
    }

    /// Whether the browser asks for reduced motion.
    #[must_use]
    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = motion;
        self
    }

    /// Whether the page runs JavaScript.
    #[must_use]
    pub fn javascript(mut self, javascript: Javascript) -> Self {
        self.javascript = javascript;
        self
    }

    /// Whether the splash screen shows.
    #[must_use]
    pub fn splash(mut self, splash: Splash) -> Self {
        self.splash = splash;
        self
    }
}

/// A Chromium with one page, ready to open the site.
///
/// Call [`Session::close`] at the end of a test. If a test fails first, dropping
/// the session still closes the browser.
#[derive(Debug)]
pub struct Session {
    page: Page,
    // Kept so the browser and the driver live as long as the page. Dropping
    // `Playwright` closes them.
    _browser: Browser,
    playwright: Playwright,
}

impl Session {
    /// Starts a session with the default [`Settings`]: no splash screen.
    ///
    /// # Errors
    ///
    /// Fails when Playwright or Chromium cannot start. Run `make e2e-setup` to
    /// install Chromium.
    pub async fn start(device: Device) -> Result<Self> {
        Self::start_with(device, Settings::default()).await
    }

    /// Starts a session with the given settings.
    ///
    /// # Errors
    ///
    /// Fails when Playwright or Chromium cannot start. Run `make e2e-setup` to
    /// install Chromium.
    ///
    /// # Panics
    ///
    /// Panics when the bundled Playwright has no preset for the device, which
    /// means a `playwright-rs` update renamed it.
    pub async fn start_with(device: Device, settings: Settings) -> Result<Self> {
        let playwright = Playwright::launch().await?;
        let preset = playwright
            .devices()
            .get(device.preset())
            .unwrap_or_else(|| panic!("Playwright has no device named {:?}", device.preset()));

        let mut options = BrowserContextOptions::builder()
            .base_url(base_url())
            .viewport(device.viewport())
            .user_agent(preset.user_agent.clone())
            .device_scale_factor(preset.device_scale_factor)
            .is_mobile(preset.is_mobile)
            .has_touch(preset.has_touch)
            .reduced_motion(
                match settings.motion {
                    Motion::NoPreference => "no-preference",
                    Motion::Reduce => "reduce",
                }
                .to_owned(),
            )
            .javascript_enabled(settings.javascript == Javascript::Enabled);
        if let Some(locale) = settings.locale {
            options = options.locale(locale);
        }

        let browser = playwright.chromium().launch().await?;
        let context = browser.new_context_with_options(options.build()).await?;
        if settings.splash == Splash::Skip {
            context
                .add_init_script("sessionStorage.setItem('splash', '1')")
                .await?;
        }
        let page = context.new_page().await?;

        Ok(Self {
            page,
            _browser: browser,
            playwright,
        })
    }

    /// The page of this session.
    pub fn page(&self) -> &Page {
        &self.page
    }

    /// Opens a path of the site and waits until the WebAssembly has made the
    /// page interactive.
    ///
    /// # Errors
    ///
    /// Fails when the page does not load, or does not hydrate in 30 seconds.
    pub async fn open(&self, path: &str) -> Result<()> {
        self.page.goto(path, None).await?;
        expect(self.page.locator("html[data-hydrated]"))
            .with_timeout(HYDRATION_TIMEOUT)
            .to_have_count(1)
            .await
    }

    /// Closes the browser and stops the Playwright driver.
    ///
    /// # Errors
    ///
    /// Fails when the driver does not stop cleanly.
    pub async fn close(self) -> Result<()> {
        self.playwright.shutdown().await
    }
}

/// The address of the site under test: `BASE_URL`, or the local server.
fn base_url() -> String {
    std::env::var("BASE_URL").unwrap_or_else(|_| DEFAULT_BASE_URL.to_owned())
}
