# Controller artwork — weathered-metal redesign

Approved Xbox 360 and Sony controller illustrations extracted from the project-generated concept art, with direct leader lines, compact button badges and no full-width action plaques. Actual game input mapping and localized text remain in Rust. The native invite decoration (third compressed image) is unchanged.

Expected controls-art.pack: 1824417 bytes, SHA-256 04d9d242b0bb6b0f4de14b39adb37e368deb24351649ede2745490830e154aba.

Import the matching asset archive into this directory. The reproducible inputs are `frame-2.png`, `frame-3.png`, `xbox-crop.png`, `sony-crop.png`, `native-decoration.zlib`, and `build_redesign.py`. Use Python 3, Pillow, numpy, OpenCV, and locally installed DejaVu Sans / DejaVu Sans Condensed Bold (font paths can be overridden with CSF_BOLD_FONT and CSF_CONDENSED_FONT). Exact compressed output can vary with dependency versions. No game assets or font files are redistributed. The original game's background and logo are sampled only in memory at runtime.

Run `python ../../tools/append_controls_art.py --verify-pack controls-art.pack` to validate the frozen pack. CI requires the checked-in authenticated pack and rejects missing or stale artwork before compilation.

Final polish: the trigger badge is tapered and deeper, the bumper badge is a slim capsule. Start/Options is connected from its badge to the real physical control. Left leaders are extended at runtime using the actual rendered text width. The generator now reads the included native-decoration.zlib directly, without needing a previous pack.

Routing refinement: the generator asserts at most two segments per wire. The left horizontal leg is drawn as a single runtime stroke through the measured text gap to the baked diagonal; right badges and labels move 15 logical pixels to the right. Controller shells and native invite stream unchanged.

Shoulder polish: distinct lower textured shoulder controls are reconstructed over the original shell, with etched LT/LB/RT/RB and L1/R1 legends. Both columns use 42-logical-pixel row spacing. The left leaders are fully rendered by a single runtime polyline per relief layer; the baked artwork contains no partial left wire. Start/Options is a straight line. The native invite stream is unchanged.

Final face-button cleanup: use editable `controller-base-2.png` and `controller-base-3.png` as the unlettered, shoulder-separated source shells. `build_redesign.py` repairs affected face buttons from each shell's intact neighboring button, restores symbols and removes baked prototype marks. The two original concept crops remain archived inputs; the base PNGs are the current build inputs. Left badges and runtime text move inward by 22 logical pixels; runtime leaders keep a six-pixel text clearance. No labels are printed directly on the shoulders. Original invitation decoration stream unchanged.

Sony shell refinement: repaired lower-left grip outline using the opposite grip as geometry reference, removed the SONY wordmark from the touchpad, redrew the L1/R1 shoulder cap contours. Updated editable controller-base-3.png. Xbox artwork and native invite compressed streams are byte-identical to 501309ae. All callout coordinates are unchanged.

Sony analog-stick repair: use the approved corrected stick artwork in controller-base-3.png, with both circular housings fully included in the shell alpha mask. Remove the baked prototype leader by sampling adjacent ring sectors at the same radius. No callout coordinate changes; left-stick press and axis leaders remain dynamic and separate. Xbox and native invite streams remain byte-identical.

Owner-approved reconstructed Sony stick housings (2026-12-01). The corrected source shell is included. Frozen Xbox and native decoration streams remain byte-identical to the previous authenticated pack. Regeneration was verified against the new pack in the local build environment.
