// The fonts every HTML doc gets (docs/36-html-docs.md §4), as `data:font/woff2;base64,…` URLs inside the bundle: nothing is fetched. Vite's `?inline` is why this file is not part of
// `pageForFrame.ts`, which is plain TypeScript and is tested without a bundler. What the files are and where they come from: `fonts/README.md`.

import mono from "./fonts/GeistMono-Variable.woff2?inline";
import pixel from "./fonts/GeistPixel-Square.woff2?inline";
import sans from "./fonts/Geist-Variable.woff2?inline";
import type { FontUrls } from "./pageForFrame.ts";

export const FRAME_FONTS: FontUrls = { sans, mono, pixel };
