# CSP exceptions

The site's Content-Security-Policy is set once, for every page (`/*`), in `public/_headers`. This file registers any
page that needs a **relaxed** policy on top of that baseline. `hygiene:csp-exceptions` fails if a per-path CSP in
`public/_headers` is missing here, or if an entry here no longer matches one there.

## Baseline (`/*`)

No inline styles or scripts, nothing framed, and no third-party origins at all: scripts, styles, fonts and images
come from the site itself, with `data:` allowed for images only (the favicon). The site's own tests check that no
page needs more.

## Exceptions

None. To add one, put a `### /path` heading here with these fields, then the matching rule in `public/_headers`:
Origin allowed, Directives added, Loader SRI, Why, Approved by, Data leaving site, Refresh policy.
