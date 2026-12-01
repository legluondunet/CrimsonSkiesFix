# Controller artwork — weathered-metal redesign

Approved Xbox 360 and Sony controller illustrations extracted from the project-generated concept art, with direct leader lines, compact button badges and no full-width action plaques. Actual game input mapping and localized text remain in Rust. The native invite decoration (third compressed image) is unchanged.

Expected controls-art.pack: 1823711 bytes, SHA-256 d12eed50dff5f38e58a79fe36e311a930e86c4eb5fc9afaf6fabdd8b09bd6d98.

Import the matching asset archive into this directory. The reproducible inputs are `frame-2.png`, `frame-3.png`, `xbox-crop.png`, `sony-crop.png`, `native-decoration.zlib`, and `build_redesign.py`. Use Python 3, Pillow, numpy, OpenCV, and locally installed DejaVu Sans / DejaVu Sans Condensed Bold (font paths can be overridden with CSF_BOLD_FONT and CSF_CONDENSED_FONT). Exact compressed output can vary with dependency versions. No game assets or font files are redistributed. The original game's background and logo are sampled only in memory at runtime.

Run `python ../../tools/append_controls_art.py --verify-pack controls-art.pack` to validate the frozen pack. CI uses the checked-in authenticated pack, or the explicitly marked migration-only PR artifact until imported.

Final polish: the trigger badge is tapered and deeper, the bumper badge is a slim capsule. Start/Options is connected from its badge to the real physical control. Left leaders are extended at runtime using the actual rendered text width. The generator now reads the included native-decoration.zlib directly, without needing a previous pack.

Routing refinement: the generator asserts at most two segments per wire. The left horizontal leg is drawn as a single runtime stroke through the measured text gap to the baked diagonal; right badges and labels move 15 logical pixels to the right. Controller shells and native invite stream unchanged.

Shoulder polish: distinct lower textured shoulder controls are reconstructed over the original shell, with etched LT/LB/RT/RB and L1/R1 legends. Both columns use 42-logical-pixel row spacing. The left leaders are fully rendered by a single runtime polyline per relief layer; the baked artwork contains no partial left wire. Start/Options is a straight line. The native invite stream is unchanged.
