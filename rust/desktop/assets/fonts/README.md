Fonts the desktop game draws with, on every platform (embedded in the executable).

- Inter (Medium for body text; SemiBold, Bold, ExtraBold and Black for labels and headings), copyright 2016-2023 The Inter Project Authors, https://github.com/rsms/inter. SIL Open Font License 1.1 (OFL-1.1.txt). Medium comes from the Inter 4.1 release.
- JetBrains Mono Bold (key caps), copyright 2020 JetBrains s.r.o., https://github.com/JetBrains/JetBrainsMono. SIL Open Font License 1.1 upstream (Debian packages it under Apache-2.0).
- Barlow Semi Condensed (Medium, SemiBold and Bold, for the text on a nation's console), copyright 2017 The Barlow Project Authors, https://github.com/jpt/barlow. SIL Open Font License 1.1.

All are subset to Latin-1 plus a few symbols with fontTools `pyftsubset` to keep the binary small. Inter Medium also keeps ▲ ○ ●, which the HUD uses.

Both licenses allow bundling with a commercial game; keep OFL-1.1.txt with any distribution and list the fonts in the in-game credits (Main menu > Credits).
