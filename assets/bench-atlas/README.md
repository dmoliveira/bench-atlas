# 🏝️ The illustrated field guide

[Live atlas](https://dmoliveira.github.io/bench-atlas/) · [Printable field map](https://dmoliveira.github.io/bench-atlas/field-map.svg) · [Report template](../../templates/dataset.html)

The islands in [islands.json](islands.json) group datasets by subject. A dataset has one home on this map and retains its individual domain, task, difficulty and access filters. Map positions run from the observatory in the upper left to the camera in the lower right. The [implementation queue](../../PRIORITIES.md) controls project scheduling.

## Artwork

Codex Images created [the archipelago](archipelago.png) and five sheets of individual illustrations. The seven vision and audio drawings come from [vision.svg](vision.svg). The pictures are editorial symbols, not samples from the datasets.

| Sheet | Left to right, then top to bottom |
|---|---|
| [Science](science.png) | cancer, har, higgs / thyroid, ecg, mol / cam, veterans, arxiv |
| [Finance](money.png) | bank, fraud, credit / ieee, santander, porto / adult, uplift, click |
| [Places](places.png) | housing, concrete, cover / bike, ames, energy / electricity, shuttle, taxi |
| [Commerce](commerce.png) | fashion, movies, rossmann / m5, otto, rel / amazon, olist, rocket |
| [Language](language.png) | mslr, news, imdb / rcv1, sift, glove / beir, telescope, compass |
| [Vision](vision.svg) | cifar, digits, mnist / esc, speech, mvtec / coco |

Each report has its own transparent 256 × 256 `symbol.webp`. To add an entry, save a new symbol in `docs/datasets/<id>/`, assign the ID in `islands.json`, then run:

```sh
make site-art       # optional artwork step, cwebp 1.6.0
make site           # Rust: pages, Markdown, chart and metadata
make check-site     # offline: membership, unique symbols and generated output
```

The first step generates 160 px card thumbnails and four map resolutions. The resized assets are checked in so normal builds only need Cargo. The Rust publisher embeds the full-size illustrations and fonts in one [SVG chart](../../templates/field-map.svg). Save it locally to view or print it. Each dataset name links to the published report.

## Optional 3D view

[islands.js](../../docs/islands.js) builds six low-poly models from geometric primitives. It batches the parts of each island into one coloured mesh. The browser loads the local Three.js bundle after choosing **3D view**. Drag, use either rotation button, or focus an island and press ← or →. The scene renders on interaction and resize; reduced motion skips the entry and rotation transitions. The same six HTML links work without WebGL. Without JavaScript, they jump to the corresponding report groups.

To rebuild the [Three.js bundle](../../docs/vendor/three-187.min.js), install `three@0.187.0` and `esbuild@0.27.3` in a temporary directory. From the repository root, set `TOOLS` to that directory, then run:

```sh
NODE_PATH="$TOOLS/node_modules" "$TOOLS/node_modules/.bin/esbuild" assets/bench-atlas/three-entry.js \
  --bundle --minify --legal-comments=eof --platform=browser --target=es2020 \
  --format=iife --global-name=AtlasThree \
  --banner:js='/*! Three.js r187 | MIT | (c) 2010-2026 three.js authors | three-LICENSE.txt */' \
  --outfile=docs/vendor/three-187.min.js
```

Three.js is distributed under [MIT](../../docs/vendor/three-LICENSE.txt). The locally served Latin variable fonts are [DM Sans](../../docs/fonts/dm-sans-OFL.txt) from `@fontsource-variable/dm-sans@5.3.1` and [Fraunces](../../docs/fonts/fraunces-OFL.txt) from `@fontsource-variable/fraunces@5.3.2`, under the SIL Open Font License.

## Rendering checks · 17 December 2026

The [illustrated catalogue](https://github.com/dmoliveira/bench-atlas/tree/232ba90/docs) was compared with the [previous catalogue](https://github.com/dmoliveira/bench-atlas/tree/04db3c1/docs) over local HTTP.

- **Search:** all eight access selections returned the same IDs, with counts 50, 24, 4, 12, 4, 9, 26 and 8 in menu order. The queries `fraud`, `RMSE`, `UCI`, `TF-IDF` and `Newsgroups` returned the same 2, 5, 8, 2 and 1 reports.
- **Map:** Playwright checks in Chromium, Firefox and WebKit covered island selection, keyboard navigation, dragging, view changes, report links and 15 viewport widths from 320 to 1920 px. The printable image had 50 distinct report destinations. With scripts disabled all 50 cards and six group anchors remained available. With WebGL disabled the illustrated map still filtered the catalogue.
- **Reports:** at 360 px all 50 reports showed the intended symbol, subject link and structured image URL. All 12 split bars matched the counts in the corresponding `stats.json` files.
- **Image sizes:** on a 390 × 920 CSS pixel viewport at 1×, loading all 50 cards in Chromium used 957,454 bytes versus 2,331,948 bytes for the same illustrated page with the full-size map and symbols. These are uncompressed HTTP body totals including the image files in their encoded formats. The optional 3D bundle and printable chart are separate requests.
