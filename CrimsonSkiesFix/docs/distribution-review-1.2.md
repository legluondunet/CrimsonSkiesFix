# 1.2 distribution review — build preparation

Reference: RC1 6cd75d0, CI 46841736933, Windows job 143323821843.

- Locked target package inventory: first-party GPL-3.0-or-later; external declarations include MIT, Apache-2.0, 0BSD, Unlicense, Zlib and the pinned GPL-3.0-or-later Git dependency. These are Cargo metadata declarations, not a linkage or legal opinion.
- SDL3 3.4.18 official x86 ZIP and DLL are hash checked. SDL3 license is included separately in the installer and candidate archive.
- Git dependency retention branch dependency/crimsonskiesfix-1.1 points to a869653e85f3786fdb82f9f9856d7b14bd25d585. Preserve it. Exact source and build recipe URLs, Cargo locks and toolchain identity are recorded.
- RC1 package-level notice collection excluded THIRD_PARTY_NOTICES.md because its filename was not recognized. It contains the MIT attribution to thehack904. The final build expands matching to third-party notice/license filenames and CI checks that the actual attribution is present; regression assertions added. Archive and embedded notice bytes must match.
- Final manual native Windows test waived by maintainer; RC1 Wine real-game checks with Log=0 and Log=1 accepted. Exact final build still requires CI.
- Existing user-managed README files remain untouched; new installations receive the current README. No changes to input mappings or rendering.
- Only a single downloadable x86 installer, with accompanying documentation and notices; transient synthetic test transport removed by CI.

Outstanding before publication: final CI and archive verification, review nested third-party and toolchain notices and durable corresponding-source availability. This review is not a legal determination, including with respect to proprietary game files or applicable law. Do not bundle the original game or Microsoft updater. No automatic release workflow or tag created.
