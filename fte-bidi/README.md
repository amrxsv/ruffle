# Arabic text and paragraph direction in Flash

## What the game requests

[La Qoyood (لا قيود)](https://github.com/Salwan/emerge-lakoyod/tree/ca3f0332de12b46dfe4e8e31a8c4b042a04be728) uses [StringTextLineFactory](https://github.com/Salwan/emerge-lakoyod/blob/ca3f0332de12b46dfe4e8e31a8c4b042a04be728/cmg/CMGTLFLabel.as). Its span requests RTL and right alignment. The game then places each label at half the stage width minus half the measured width minus three pixels. This makes the intended center x=397 on the 800-pixel stage. Do not hardcode the offset in the player. [The game scene](https://github.com/Salwan/emerge-lakoyod/blob/ca3f0332de12b46dfe4e8e31a8c4b042a04be728/game/GameScene.as) uses the same calculation for two lines of verse, the title and the author.

The test uses a local Flex build of that source. The compiled game contains a DefineFont3 tag for game_font, although the label requests embedded CFF. The player can therefore resolve a system fallback. The screenshots demonstrate layout with the resolved faces, without claiming parity with the author's original font. Game binaries and fonts are excluded.

## Choosing a direction

[Unicode UAX #9 P2/P3](https://www.unicode.org/reports/tr9/#P2) uses the first strong character outside isolates for automatic direction. An initial number, bracket or emoji is not necessarily strong. [HL1](https://www.unicode.org/reports/tr9/#HL1) permits an explicit paragraph level. An Arabic majority heuristic would fail for English UI with Arabic titles. Alignment is a separate choice.

* **FTE / TLF**. Follow the [TextBlock API](https://doc.neolao.com/as3_langref/flash/text/engine/TextBlock.html). Use parity for the base direction, including when the first word is Latin. Keep raw text and offsets in logical UTF-16. Measure the shaped advance separately from the requested width.
* **Classic TextField in Rufur**. [Issue 82](https://github.com/TurkishTM/rufur/issues/82) and [PR 87](https://github.com/TurkishTM/rufur/pull/87) already cover the first-strong problem and propose an explicit player setting. Prefer auto by default with an explicit per-content override. A player-wide forced direction risks changing unrelated labels. A good follow-up would test wrapped paragraphs, differently colored spans, isolates and changing the setting after a field is laid out. This patch does not change classic fields.
* **Earlier upstream work**. [24927](https://github.com/ruffle-rs/ruffle/pull/24927) targets FTE ordering. Its review calls for drawing in TextLine. [24934](https://github.com/ruffle-rs/ruffle/pull/24934) targets classic device fields and Flash-style selection behavior. [23625](https://github.com/ruffle-rs/ruffle/pull/23625) uses presentation forms. [24907](https://github.com/ruffle-rs/ruffle/issues/24907) covers Arabic in AVM1. None of those is evidence that a classic field should inherit the level of a separate TextBlock.
* **Implementation**. Use [unicode-bidi UTF-16 visual runs](https://docs.rs/unicode-bidi/0.3.18/unicode_bidi/utf16/struct.ParagraphBidiInfo.html) and shape each logical run in its resolved direction with [HarfRust](https://docs.rs/harfrust/0.15.0/harfrust/). This leaves ligatures, mirroring and mark offsets to the shaping engine. A reverse-string pass would reverse digits and may split combining marks or surrogate pairs. Preserve the existing path if a face cannot cover the whole line, the width is exceeded, or tabs or tracking need unsupported layout.

## Reproduction

Use Ruffle desktop from the original upstream revision 847959b0 and the test branch, with identical fonts within each pair. Use the default embedded renderer. Run Lakoyod.swf at 800 x 500, then BidiQA.swf at 640 x 480. The latter includes two pages of eight lines. Click to switch pages or pass `-Pcycle=1` for a timed transition. The left column shows the requested direction and the actual numeric bidiLevel. The vertical guide is at x=352. Read the first two lines with the same Latin prefix, then check Arabic marks, nested brackets, Latin SKU isolates, Hebrew, European and Arabic-Indic digits, ZWJ, ZWNJ, overrides and the plain Latin control. The second page sets the level after construction. A trace reports page, row, bidiLevel, width, textWidth, specifiedWidth, rawTextLength, source length and raw text equality.

TlfProbe.swf compares StringTextLineFactory with raw text, U+2029 and CR for three font names. The intermediate Windows build measured the bare title at 70.2 px and the terminated versions at 91 px. Excluding line terminators from the shaping buffer keeps the original logical length.

## What the tests establish

The standalone verifier compares visual code point indices and resolved levels using unicode-bidi 0.3.18 against [Unicode 16 BidiCharacterTest](https://www.unicode.org/Public/16.0.0/ucd/BidiCharacterTest.txt). All 45,849 LTR, 45,830 RTL and 28 auto cases passed. This verifies ordering through L2 in that library. It does not verify the glyph renderer, every font, mirroring, editing, or every Unicode version. To repeat, download the file next to this document and run `cargo run --release --manifest-path verify/Cargo.toml`.

The game and the probe are visual tests. No Adobe Flash Player reference capture was available. Multi-face runs, complete line breaking, mixed formatting, vertical text, legacy SWF outlines, external FreeType rendering, web, atom hit testing and editing remain outside this change. Avoid inferring support for these cases from screenshots.

## Results on Windows and Linux

Baseline [847959b0](https://github.com/ruffle-rs/ruffle/commit/847959b008d947c791a9f645090d4783cc00ba11) and patch [f610af57](https://github.com/amrxsv/ruffle/commit/f610af57bf558684c8f04fc6fd1d106bb90a0440) used the same movie files. The title's visible ink midpoint moved from 44.5 to 397 px on Windows and from 59 to 396 px on Linux. The stage is 800 px wide. The author credit follows the title. Both lines of the poem fit on separate lines after shaping. The Windows captures show both verses together. Under QEMU the game advances during the slow frame draw. The Linux before image shows the first verse during its fade, including its unwanted line break. Compare the stable title and credit for position.

[64 trace rows](metrics.csv) cover 16 inputs on two systems before and after. Every row preserved raw text and UTF-16 length. All 32 post-change rows reported the requested direction and a display width matching textWidth while specifiedWidth stayed at 504. Windows used a timed page change. Linux used a mouse click in Xvfb. [Terminator measurements](terminators.txt) show the Windows title at 70.2 px in all 12 final cases while the terminated source retains its extra code unit.

The newly compiled AVM2 test failed on the older runner and passed after the patch. The existing line recreation test now matches its original 579.9 px reference for fresh and recycled lines. The test runner reported 137 core passes and 33 passes across TextBlock, TextLine, TextField and fonts, including existing expected-failure baselines. It skipped 15 font cases. These are targeted checks.

The local game build has SHA-256 `81a6487c0aee22331eebf130219c583f063292a180971361c0641bf4607672a6`. The probe has SHA-256 `753202ad99f5f54bdc32ae2d3dd145626a42e9fd263ca8506d965e487a58a5c0`.

### Windows

| Scene | Before | After |
| --- | --- | --- |
| Title | ![Windows Title before](windows-title-before.png) | ![Windows Title after](windows-title-after.png) |
| Author | ![Windows Author before](windows-author-before.png) | ![Windows Author after](windows-author-after.png) |
| Poem | ![Windows Poem before](windows-poem-before.png) | ![Windows Poem after](windows-poem-after.png) |
| Direction and marks | ![Windows Direction and marks before](windows-bidi-before.png) | ![Windows Direction and marks after](windows-bidi-after.png) |
| Controls and digits | ![Windows Controls and digits before](windows-controls-before.png) | ![Windows Controls and digits after](windows-controls-after.png) |

### Linux

| Scene | Before | After |
| --- | --- | --- |
| Title | ![Linux Title before](linux-title-before.png) | ![Linux Title after](linux-title-after.png) |
| Author | ![Linux Author before](linux-author-before.png) | ![Linux Author after](linux-author-after.png) |
| Poem | ![Linux Poem before](linux-poem-before.png) | ![Linux Poem after](linux-poem-after.png) |
| Direction and marks | ![Linux Direction and marks before](linux-bidi-before.png) | ![Linux Direction and marks after](linux-bidi-after.png) |
| Controls and digits | ![Linux Controls and digits before](linux-controls-before.png) | ![Linux Controls and digits after](linux-controls-after.png) |

### Windows paragraph terminator check

| Intermediate | Final |
| --- | --- |
| ![Terminator fallback](windows-terminator-intermediate.png) | ![Consistent width](windows-terminator-final.png) |
