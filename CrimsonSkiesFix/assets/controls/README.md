# Controller artwork — weathered-metal redesign

Approved Xbox 360 and Sony controller illustrations extracted from the project-generated concept art, with direct leader lines, compact button badges and no full-width action plaques. Actual game input mapping and localized text remain in Rust. The native invite decoration (third compressed image) is unchanged.

Expected controls-art.pack: 1806998 bytes, SHA-256 82bfbfa63a19b93f02ae744a670e7ed290c94609061790d53e7b45dbbf055a97.

Import the matching asset archive into this directory. The reproducible inputs are `frame-2.png`, `frame-3.png`, `xbox-crop.png`, `sony-crop.png`, `native-decoration.zlib`, and `build_redesign.py`. Use Python 3, Pillow, numpy, OpenCV, and locally installed DejaVu Sans / DejaVu Sans Condensed Bold (font paths can be overridden with CSF_BOLD_FONT and CSF_CONDENSED_FONT). Exact compressed output can vary with dependency versions. No game assets or font files are redistributed. The original game's background and logo are sampled only in memory at runtime.

Run `python ../../tools/append_controls_art.py --verify-pack controls-art.pack` to validate the frozen pack. CI uses the checked-in authenticated pack, or the explicitly marked migration-only PR artifact until imported.
