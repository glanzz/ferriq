---
myst:
  html_meta:
    description: "Working on the Ferriq documentation: building the Sphinx site locally, page conventions, GitHub Pages deployment, and SEO setup."
---

# Working on the docs

This site is built with [Sphinx](https://www.sphinx-doc.org/), the
[Furo](https://pradyunsg.me/furo/) theme and Markdown (MyST). The sources
are in `docs/source/`, and the site deploys to GitHub Pages on its own.

## Build locally

```bash
pip install -r docs/requirements.txt
cd docs
make html            # output in docs/build/html
python -m http.server -d build/html  # preview at http://localhost:8000
```

For live reload while editing:

```bash
pip install sphinx-autobuild
make livehtml
```

CI treats warnings as errors, so do the same before pushing:

```bash
sphinx-build -W --keep-going -b html source build/html
```

## Layout

```text
docs/
├── requirements.txt        # pinned Sphinx toolchain
├── Makefile / make.bat
└── source/
    ├── conf.py             # theme, SEO, sitemap configuration
    ├── index.md            # landing page
    ├── robots.txt          # copied to the site root
    ├── _static/            # CSS, logo, favicon
    ├── getting-started/    # installation + quickstarts
    ├── guide/              # user guide (one topic per page)
    ├── examples/           # runnable example catalogue
    ├── agents/             # ferriq-mcp for AI agent developers
    ├── api/                # Rust + Python API reference pages
    ├── architecture/       # crate-level architecture
    └── contributing/       # this section
```

## Page conventions

- Write pages in Markdown (MyST). Use reStructuredText only when a directive
  needs it.
- Start every page with a `myst.html_meta.description` front-matter block.
  It becomes the `<meta name="description">` tag that search engines show.
- Use one H1 per page and go no deeper than H3, so the sidebar stays easy
  to scan.
- Take code samples from working examples or doc tests. If an API changes,
  update the docs in the same PR.
- Link source files on GitHub with full URLs
  (`https://github.com/glanzz/ferriq/blob/main/...`).

## Deployment (GitHub Pages)

`.github/workflows/docs.yml` builds the site on every push to `main` that
touches `docs/**` and deploys it to GitHub Pages at
<https://glanzz.github.io/ferriq/>. Pull requests get a build-only check with no
deploy, so broken docs don't reach `main`.

One-time repository setup (already done if the site is live):

1. On GitHub, open **Settings > Pages**.
2. Set **Source** to **GitHub Actions** instead of "Deploy from a branch".

## SEO

Search-engine indexing is set up in `conf.py`:

- `html_baseurl` adds a canonical URL to every page.
- `sphinx-sitemap` generates `sitemap.xml`.
- `robots.txt`, copied to the site root, allows all crawlers and points at
  the sitemap.
- `sphinxext-opengraph` adds OpenGraph and meta-description tags.
- Each page's description comes from its front matter, as above.

To get pages indexed sooner after large changes, submit
`https://glanzz.github.io/ferriq/sitemap.xml` in
[Google Search Console](https://search.google.com/search-console) and
[Bing Webmaster Tools](https://www.bing.com/webmasters).
