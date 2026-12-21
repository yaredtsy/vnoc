# Fonts of the HTML docs

Three files of the Geist family (Vercel, with Basement Studio and Andrés Briganti), taken unchanged from the npm package `geist` 1.9.2 (`dist/fonts/`):

| File | In the package | Used for |
|---|---|---|
| `Geist-Variable.woff2` | `geist-sans/Geist-Variable.woff2` | `--vnoc-font`: what a page reads in |
| `GeistMono-Variable.woff2` | `geist-mono/GeistMono-Variable.woff2` | `--vnoc-mono`: code and labels |
| `GeistPixel-Square.woff2` | `geist-pixel/GeistPixel-Square.woff2` | `--vnoc-pixel`: a page's title and section labels |

They are licensed under the SIL Open Font License 1.1: `OFL.txt` is the package's `LICENSE.txt`, unchanged. `scripts/notices.mjs` copies it into `extension/THIRD_PARTY_NOTICES.md`, which the VSIX carries.

`frameFonts.ts` imports them with Vite's `?inline`, so their bytes are in the webview bundle as `data:font/woff2;base64,…` URLs; `pageForFrame` puts them in front of every page as `@font-face` rules (docs/36-html-docs.md §4).

The package itself is not a dependency: it lists `next` as a peer dependency, and pnpm would install `next` and its native image libraries for three font files. To update the fonts: `npm pack geist@<version>`, copy the three files and `LICENSE.txt` from `package/`, and change the version above.
