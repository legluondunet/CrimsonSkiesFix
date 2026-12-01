# Controller artwork — weathered-metal redesign

Approved Xbox 360 and Sony controller illustrations extracted from the project-generated concept art, with direct leader lines, compact button badges and no full-width action plaques. Actual game input mapping and localized text remain in Rust. The native invite decoration (third compressed image) is unchanged.

Expected controls-art.pack: 1807240 bytes, SHA-256 39430b93f19ec0a3363992c4a7f8665e1c79d9c384e5764472754d66b8f54ada.

Import the matching asset archive into this directory. The reproducible inputs are `frame-2.png`, `frame-3.png`, `xbox-crop.png`, `sony-crop.png`, `native-decoration.zlib`, and `build_redesign.py`. Use Python 3, Pillow, numpy, OpenCV, and locally installed DejaVu Sans / DejaVu Sans Condensed Bold (font paths can be overridden with CSF_BOLD_FONT and CSF_CONDENSED_FONT). Exact compressed output can vary with dependency versions. No game assets or font files are redistributed. The original game's background and logo are sampled only in memory at runtime.

Run `python ../../tools/append_controls_art.py --verify-pack controls-art.pack` to validate the frozen pack. CI uses the checked-in authenticated pack, or the explicitly marked migration-only PR artifact until imported.

Final polish: the trigger badge is tapered and deeper, the bumper badge is a slim capsule. Start/Options is connected from its badge to the real physical control. Left leaders are extended at runtime using the actual rendered text width. The generator now reads the included native-decoration.zlib directly, without needing a previous pack.
