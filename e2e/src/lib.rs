//! Helpers for the browser tests in `tests/site.rs`.
//!
//! `make e2e` builds the site, serves it with `wrangler dev` as Cloudflare
//! would (`e2e/run.sh`), and then runs `cargo test` in this crate. Each test
//! starts its own [`Session`]:
//! a Playwright driver, a Chromium, and one page with the settings of a [`Device`].
//!
//! The tests read the page only through Playwright: locators, assertions, and
//! boxes ([`rect`]). They run no JavaScript of their own in the page.
//!
//! The [`openai`] module is a local stand-in for the `OpenAI` API, so the Ask AI
//! test spends no money.

pub mod openai;
pub mod rect;
pub mod ui;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use playwright_rs::{
    APIRequestContext, APIRequestContextOptions, Browser, BrowserContextOptions, Cookie, Page,
    Playwright, Result, Viewport, WaitUntil, expect,
};

/// Address of the site when `BASE_URL` is not set. It matches `SITE_PORT` in
/// `e2e/run.sh`.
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
    /// The page stays as the HTML file holds it.
    Disabled,
}

/// Settings for one [`Session`] on top of its [`Device`].
#[derive(Debug, Clone, Default)]
pub struct Settings {
    locale: Option<String>,
    user_agent: Option<String>,
    motion: Motion,
    javascript: Javascript,
}

impl Settings {
    /// The browser language, such as `pt-BR`. Unset, Chromium uses `en-US`.
    #[must_use]
    pub fn locale(mut self, locale: &str) -> Self {
        self.locale = Some(locale.to_owned());
        self
    }

    /// The `User-Agent` of the browser, in place of the one of the device.
    #[must_use]
    pub fn user_agent(mut self, user_agent: &str) -> Self {
        self.user_agent = Some(user_agent.to_owned());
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
    /// Starts a session with the default [`Settings`].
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
            .user_agent(
                settings
                    .user_agent
                    .unwrap_or_else(|| preset.user_agent.clone()),
            )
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

    /// Waits until the page has loaded no file for half a second, so the fonts
    /// are in and the text has its final width.
    ///
    /// # Errors
    ///
    /// Fails when the page keeps loading files for 30 seconds.
    pub async fn wait_for_fonts(&self) -> Result<()> {
        self.page
            .wait_for_load_state(Some(WaitUntil::NetworkIdle))
            .await
    }

    /// Stores a cookie for the site in the browser, as the site itself would.
    ///
    /// # Errors
    ///
    /// Fails when the browser does not take the cookie.
    pub async fn set_cookie(&self, name: &str, value: &str) -> Result<()> {
        let cookie = Cookie::new(name, value).url(format!("{}/", base_url()));
        self.page.context()?.add_cookies(&[cookie]).await
    }

    /// A client that sends HTTP requests to the site without a page, for
    /// checks of headers and status codes. Paths are relative to the site.
    ///
    /// # Errors
    ///
    /// Fails when the Playwright driver cannot make the client.
    pub async fn request(&self) -> Result<APIRequestContext> {
        let options = APIRequestContextOptions::default().base_url(base_url());
        self.playwright.request().new_context(options).await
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

/// The address of the site under test, with no `/` at the end: `BASE_URL`, or
/// the site on this machine.
pub fn base_url() -> String {
    std::env::var("BASE_URL").unwrap_or_else(|_| DEFAULT_BASE_URL.to_owned())
}

/// The year in UTC at `time`, such as 2026.
///
/// # Panics
///
/// Panics when `time` is before 1970.
pub fn utc_year(time: SystemTime) -> u64 {
    const SECONDS_PER_DAY: u64 = 86_400;
    let mut days = time
        .duration_since(UNIX_EPOCH)
        .expect("the time is after 1970")
        .as_secs()
        / SECONDS_PER_DAY;
    let mut year = 1970;
    loop {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let length = if leap { 366 } else { 365 };
        if days < length {
            return year;
        }
        days -= length;
        year += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn year_at(seconds: u64) -> u64 {
        utc_year(UNIX_EPOCH + Duration::from_secs(seconds))
    }

    #[test]
    fn the_year_changes_at_midnight_utc_on_new_years_day() {
        assert_eq!(year_at(0), 1970);
        // 2000-12-31T23:59:59Z and 2001-01-01T00:00:00Z: 2000 is a leap year.
        assert_eq!(year_at(978_307_199), 2000);
        assert_eq!(year_at(978_307_200), 2001);
        // 2100-01-01T00:00:00Z, after 2096, the last leap year of the century.
        assert_eq!(year_at(4_102_444_800), 2100);
        assert_eq!(year_at(4_102_444_799), 2099);
    }
}
