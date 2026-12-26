# The website (phase 8)

Terror's site is generated from the repository by `go run ./site` and published to Cloudflare by Workers
Builds on every push to `main`. Tinsel's follows the same shape, and is live at <https://terminaloftinsel.com>. [website.md](website.md) says how to change it.

| | Terror | Tinsel |
|-|--------|--------|
| [x] | `site/` Go program reading `internal/monsters` | `site/` is a second crate in a Cargo workspace (`tinsel-site`), reading the program's own library (`src/lib.rs`); cargo-dist still ships only the CLI |
| [x] | `html/template` files, one per page kind plus a base | plain Rust: `site/src/html.rs` is the shell and `site/src/pages.rs` a function per page, with no template dependency |
| [x] | pages: home, roster, one per monster, privacy, 404 | home, roster, one per creature with its portrait and colours, the advent calendar (a Tinsel extra), privacy, 404 |
| [x] | course pages rendered from `course/` | `site/src/course.rs` renders each lesson with pulldown-cmark into `night-school/`; no code highlighter, so nothing is loaded from another site |
| [x] | `sitemap.xml`, `robots.txt`, `llms.txt` generated | the same |
| [x] | no inline styles or scripts; CSP in `public/_headers`; per-monster colours as generated CSS classes | the same, and stricter: nothing is loaded from another site |
| [x] | self-hosted fonts with their licences | Fraunces, Inter and JetBrains Mono, as variable fonts, with their OFL texts |
| [x] | README install, games and rituals copy repeated on the landing page | the same; the command table is generated from clap |
| [x] | hero GIF and screenshots from `docs/assets`; a social card | the hero recording plays on the home page as a video made from the GIF, `docs/assets/` is copied to the site, and every page names the social card `site/static/og-image.png` in its `og:image` |
| [x] | `go test ./site` builds the site and checks every internal link | `cargo test -p tinsel-site`: links, the CSP, colour contrast, the sitemap and llms.txt |
| [x] | `wrangler.jsonc`, Workers Builds deploys `main` | `.github/workflows/site.yml` builds in GitHub Actions and deploys with wrangler to `terminaloftinsel.com` on every push to `main` |
| [x] | slopstopper profile `ui`: smoke, e2e, accessibility, SEO, links, web vitals, DAST | the same profile, checking every pull request against a local build and the live site on a schedule |
| [x] | a doc on changing the website | [website.md](website.md) |

## Still to do

- The privacy page says per-request logs are off and nothing is loaded from other sites. Both are true of
  the configuration in the repository, and nobody has yet checked them against the Cloudflare project.
- `www.terminaloftinsel.com` is not attached, so only the bare domain answers.
- slopstopper's checks of the live site run on a schedule. Nothing starts them straight after a deploy.
