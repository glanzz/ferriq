# Self-hosted fonts

The docs use IBM Plex Sans for text and IBM Plex Mono for code. The files
are served from here instead of from Google Fonts, so a page view makes no
request to another site.

- IBM Plex Sans: `plex-sans-latin.woff2`, `plex-sans-latin-ext.woff2`. One
  variable font per subset covers weights 300 to 600.
- IBM Plex Mono: `plex-mono-400-*.woff2` and `plex-mono-500-*.woff2`.

Only the `latin` and `latin-ext` subsets are kept, since the site is in
English.

Both families are licensed under the SIL Open Font License 1.1. The full
text is in `Plex-OFL.txt`, as the license requires when the files are
redistributed.

To update them, request
`https://fonts.googleapis.com/css2?family=IBM+Plex+Sans:wght@300;400;600&family=IBM+Plex+Mono:wght@400;500`
with a current desktop browser's user agent, take the `src` URLs of the
`latin` and `latin-ext` blocks (unicode ranges starting `U+0000-00FF` and
`U+0100-02BA`), and download them under the names above.
