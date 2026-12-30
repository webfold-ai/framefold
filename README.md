# framefold

![framefold](assets/social-card.png)

A Rust program that draws HTML and CSS compositions into video frames and encodes them to MP4, without opening a browser.

## Status

Early (version 0.1.0). Not published on crates.io. It supports its own bounded subset of HTML and CSS, timeline handling, text and shapes. It is not a general browser and does not match every web page pixel for pixel. No speed or memory comparison is published. The commands below are the ones the binary defines. They were not run for this README, so treat them as not verified here.

## What it does

A composition is a folder with an HTML layout, CSS, fonts and an optional timeline script. Framefold parses the layout, lays out the text, paints each frame into an RGBA canvas, and passes the frames to an encoder to make a video. Rendering a short clip from a web layout normally means driving a browser for every frame. Framefold does the drawing itself instead.

The text layout comes from the `ruler` crate, and the video encoding comes from the `transcode` crate. Both are git dependencies. Framefold reads WOFF2 fonts, with a Brotli decoder from the `brotli` crate. An optional feature (`rquickjs`) runs a composition's own timeline script in an embedded JavaScript engine so that its animation times can be read. Everything except timeline extraction works without that feature.

The `framefold` binary runs the renderer as a separate process, so a failed render costs one job and not the server around it. The library also exposes `Canvas` for drawing frames directly.

## Quick start

```sh
cargo run --bin framefold -- probe <composition-dir>
cargo run --bin framefold -- render <composition-dir> <out.mp4> --fps 30 --seconds 5
```

`probe` inspects a composition. `render` writes the video. See `src/lib.rs` and `src/bin/framefold.rs` for the current limits. The `examples/` folder has small Rust programs for a card, a still image, a parity check and a redundancy check.

## Scope and non-goals

- It is not a browser and runs no arbitrary web page.
- A 1080p render uses a lot of CPU and memory.
- Only the HTML and CSS it supports are drawn. Anything else is left out or approximated.

## Licence

Apache License 2.0. See `LICENSE` for the full text.

This was the Functional Source License 1.1 with an Apache-2.0 future licence (FSL-1.1-ALv2) until 2026-11-29, when the
copyright holder converted it to Apache-2.0 under the FSL's own Grant of Future License. `CONVERSION.md` says what that
means for the `v0.1.0` release, which remains under the FSL.

## Attribution

Uses `ruler` and `transcode` (Webfold AI crates) and the `brotli` and `rquickjs` crates. Each keeps its own licence.

## Security contact

There is no `SECURITY.md` in this repository yet. Report vulnerabilities privately to the repository owners by opening a private security advisory on GitHub. Do not open a public issue.

### Historical Glossa comparison

The default parity tests use the checked-in browser fixture. Run `bash tests/visual/glossa.sh verify` separately to compare Glossa against its original Hyperframes PNGs. The script looks in the sibling `glossa/brag-output/composition` and `/var/tmp/hf-seq`, or reads `FRAMEFOLD_COMPOSITION` and `FRAMEFOLD_REFERENCE`. It rejects missing frames and the default demonstration fixture. It writes an inventory of the composition files and reference PNGs to stdout after both tests pass. Set `FRAMEFOLD_GLOSSA_MANIFEST` to a trusted inventory for an exact input check.

If only the composition survives, set `HYPERFRAMES_CLI` to the reviewed hyperframes.mjs and `FRAMEFOLD_REFERENCE` to a new output path. Run `bash tests/visual/glossa.sh render` to create and test new PNGs. Record the renderer and browser versions alongside the inventory. Keep private compositions and their assets outside this public checkout.
