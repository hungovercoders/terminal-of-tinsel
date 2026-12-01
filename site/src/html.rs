//! The shell every page shares, and escaping.

use terminal_of_tinsel::host;
use terminal_of_tinsel::rng::Rng;

use crate::{NAME, Page, REPO, theme_class};

/// Text made safe to put in HTML, in an element or a quoted attribute.
pub fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// A page's absolute address. The home page is the site's root.
pub fn address(base: &str, path: &str) -> String {
    match path {
        "index.html" => base.to_string(),
        _ => format!("{base}{path}"),
    }
}

const FAVICON: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100'%3E%3Ctext y='.9em' font-size='90'%3E%F0%9F%8E%84%3C/text%3E%3C/svg%3E";

/// The whole document for a page.
pub fn shell(page: &Page, base: &str) -> String {
    let root = page.root();
    let title = match page.path.as_str() {
        "index.html" => format!("{NAME}: Channel 25's Midwinter Special, live in your terminal"),
        _ => format!("{} · {NAME}", page.title),
    };
    let url = address(base, &page.path);
    let mut classes = format!("section-{}", page.section);
    if let Some(id) = &page.theme {
        classes.push_str(&format!(" themed {}", theme_class(id)));
    }
    if page.engraving {
        classes.push_str(" engraving");
    }
    let current = |section: &str| {
        if page.section == section {
            " aria-current=\"page\""
        } else {
            ""
        }
    };
    // The same sign-off on every build, so the pages don't change for no reason.
    let sign_off = host::sign_off(&mut Rng::new(25));
    format!(
        r##"<!doctype html>
<html lang="en-GB">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<meta name="description" content="{description}">
<meta name="theme-color" content="{background}">
<link rel="canonical" href="{url}">
<meta property="og:type" content="website">
<meta property="og:site_name" content="{NAME}">
<meta property="og:title" content="{og_title}">
<meta property="og:description" content="{description}">
<meta property="og:url" content="{url}">
<meta property="og:image" content="{image}">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="{NAME}: the creatures of Christmas folklore, live in your terminal">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="{og_title}">
<meta name="twitter:description" content="{description}">
<meta name="twitter:image" content="{image}">
<link rel="icon" href="{FAVICON}">
<link rel="preload" href="{root}static/fonts/inter-latin-wght-normal.woff2" as="font" type="font/woff2" crossorigin>
<link rel="preload" href="{root}static/fonts/mountains-of-christmas-latin-700-normal.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="{root}static/fonts/fonts.css">
<link rel="stylesheet" href="{root}static/style.css">
<link rel="stylesheet" href="{root}static/themes.css">
</head>
<body class="{classes}">
<div class="snow" aria-hidden="true"></div>
<a class="skip" href="#main">Skip to content</a>
<header class="topbar">
  <a class="brand" href="{root}index.html"><span class="onair"><span class="dot"></span>ON AIR</span><span class="brand-name">Terminal of <em>Tinsel</em></span></a>
  <nav class="topnav" aria-label="Site">
    <a href="{root}index.html"{home}>Tonight</a>
    <a href="{root}creatures/index.html"{creatures}>The Roster</a>
    <a href="{root}advent.html"{advent}>Advent</a>
    <a href="{root}night-school/index.html"{school}>Night School</a>
    <a href="{REPO}" rel="noopener">GitHub</a>
  </nav>
</header>
<div class="lights" aria-hidden="true"></div>
<main id="main">
{body}
</main>
<div class="treeline" aria-hidden="true"></div>
<footer class="signoff">
  <p class="host-line"><em>"{sign_off}"</em><span class="by">{host}, {channel}</span></p>
  <ul class="foot-nav">
    <li><a href="{REPO}">Source on GitHub</a></li>
    <li><a href="{REPO}/releases/latest">Releases</a></li>
    <li><a href="{REPO}/blob/main/CONTRIBUTING.md">Contribute a creature</a></li>
    <li><a href="{root}night-school/index.html">Night School</a></li>
    <li><a href="{root}privacy.html">Privacy</a></li>
  </ul>
  <p class="small">{NAME} is free software, dedicated to the public domain under CC0. No cookies, no tracking scripts, no per-request logs. {host} and {channel} are fictional. The creatures are folklore, and the quotations are from books long out of copyright.</p>
</footer>
<script src="{root}static/site.js" defer></script>
</body>
</html>
"##,
        title = esc(&title),
        og_title = esc(&page.title),
        // The card other sites show beside a link. They need its full address.
        image = esc(&format!("{base}static/og-image.png")),
        description = esc(&page.description),
        background = crate::BACKGROUND,
        home = current("home"),
        creatures = current("creatures"),
        advent = current("advent"),
        school = current("school"),
        body = page.body,
        sign_off = esc(sign_off),
        host = host::NAME,
        channel = host::CHANNEL,
    )
}
