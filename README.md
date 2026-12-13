<h1 align="center">Glyphs - Vector Font Outline Compiler for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-3178c6?style=flat" alt="Version 2026"></p>

<p align="center"><i>Glyphs - glyph outline editor, font compiler, component interpolation, anchor management</i></p>

<p align="center"><img src="./assets/cover.png" alt="Glyphs on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Start the Installer</h2>

<p align="center">
  <a href="https://jianalmeida6055.github.io/glyphs/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Glyphs

Glyphs is a font editor and compiler by Glyphs Software that turns vector glyph outlines into installable font files. It handles components, anchors, and interpolation for static and variable fonts on Windows, producing OpenType, TrueType, and UFO output.

## Requirements
​
| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit, 1909) | Windows 11 (64-bit, 22H2 or later) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 capable | DirectX 12 capable, 2 GB VRAM |
| Storage | 500 MB free | 2 GB SSD free |
| Fonts | Python 3.9 runtime for scripts | Python 3.11 with Glyphs module installed |

## Recipes

### Recipe 1: Draw a glyph and add it to a new font

Start a minimal font with one drawn character.

1. Choose File > New to create an untitled font, then double-click a cell in the Font View grid.
2. Pick the Draw tool (P) and draw the outline on the canvas.
3. Set the advance width in the Metrics panel on the right side.
4. Press Cmd/Ctrl+S, name the file, and save as a .glyphs source.

**Gotcha:** A glyph with no Unicode value will not export; assign one in the Glyph Info panel before compiling.

### Recipe 2: Attach an accent using anchors

Build a composite letter so diacritics align across masters.

1. Open both the base letter and the combining accent in Edit View tabs.
2. Add an anchor named `top` to the base glyph and a matching `top` anchor to the accent.
3. In the accent, choose Glyphs > Add Component and pick the base glyph.
4. Set the component's alignment to the `top` anchor in the component settings.

**Gotcha:** Anchor names are case-sensitive, so `Top` and `top` will not link.

### Recipe 3: Set up a two-master interpolation

Interpolate a weight axis between Light and Bold masters.

1. Choose File > Font Info > Masters and duplicate the existing master.
2. Rename the masters and set the Weight axis values under the Axes tab.
3. Draw corresponding outlines in both masters, keeping point order and anchor names identical.
4. Switch to the Instance preview in Edit View to check intermediate weights.

**Gotcha:** Mismatched point counts between masters break interpolation silently, so use Path > Correct Path Direction first.

### Recipe 4: Export a static OpenType font

Compile the source into installable OTF files.

1. Open File > Export and select the OTF format.
2. Choose the instances to export and confirm the target folder.
3. Click Export and wait for the compile log to finish.
4. Install the resulting .otf via right-click > Install for all users.

**Gotcha:** Unresolved overlaps and open contours produce warnings; run Path > Remove Overlap before exporting.

### Recipe 5: Generate a variable font from instances

Produce a single variable font covering the full weight range.

1. In Font Info > Instances, define each named instance with its axis coordinates.
2. Open File > Export and pick the Variable Font option.
3. Set the axis ranges and confirm interpolation compatibility.
4. Export and verify the axis slider in a browser preview.

**Gotcha:** An instance that sits outside the defined axis range gets clamped on export.

### Recipe 6: Run a Python script on the open font

Automate a repeatable edit across all glyphs.

1. Open Window > Macro Panel.
2. Paste or load a script that iterates `Glyphs.font.glyphs`.
3. Click Run and review the console output for errors.
4. Save the .glyphs file to keep the changes.

**Gotcha:** The Macro Panel edits the live font in memory; unsaved changes are lost if you close without saving.

## FAQ

### Can Glyphs open and edit UFO or designspace files?

Yes. Glyphs imports UFO 3 packages and .designspace files, and it exports both formats alongside its native .glyphs source.
​
### How do I keep point order consistent between masters?

Use Path > Correct Path Direction on every master and keep the same start point per contour. The compatibility checker in Edit View flags remaining mismatches.

### Does Glyphs support color and OpenType SVG glyphs?

Yes. Add a color layer or an SVG layer to a glyph, then enable the relevant OpenType feature before export.

### Can I build hinting for TrueType output?

Use the autohinter in File > Export under the TrueType options, or attach manual `ttfs` instructions per glyph in the Hints panel.

## Notes

Glyphs is a product of Glyphs Software. Windows, OpenType, TrueType, UFO, and Python are the property of their respective owners. Feature availability and dialog names may change between Glyphs releases; consult the in-app documentation for the exact version.

<!-- m:275cf64b76 -->
