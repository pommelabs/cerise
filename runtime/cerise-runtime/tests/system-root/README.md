# Test system root

Cerise's tests are their own host, so they install their own small OS
(`cerise_runtime::system::Folders` over this folder) for the system fonts
and SF Symbols that Pomme ships in its `pomme-system` crate.

- `System/Library/Fonts`: Pomme's Inter, Inter Display and DejaVu Sans
  Mono (SIL OFL 1.1 and the DejaVu licence, beside them), cut down to
  Latin text with fontTools:

      pyftsubset FONT.ttf --unicodes="U+0020-007E,U+00A0-00FF,U+2010-2027,U+2030-203A,U+2212" \
          --layout-features='kern,tnum' --drop-tables-=kern \
          --name-IDs='*' --name-languages='*' --notdef-outline

- `System/Library/CoreServices/CoreGlyphs.bundle`: Pomme's Material
  Symbols subset (Apache 2.0) and its SF-name map, as is.

Pomme's conformance and visual tests check rendering with the full fonts.
