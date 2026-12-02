# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-01

### Added

- Folder view with a large preview and a filmstrip of surrounding photos.
- Raw + JPEG files sharing a stem are treated as one photo.
- Raw files are shown through their embedded JPEG preview (Fuji RAF, Nikon NEF, Canon CR2/CR3,
  Sony ARW, DNG, Olympus ORF, Panasonic RW2, Pentax PEF, ...), no raw decoding libraries.
- Pick / reject / unlabel with `P`, `X`, `U`; navigate with arrow keys, `Home`, `End`.
- Touch and mouse swipes: left/right to navigate, up to pick, down to reject, same direction
  again to undo.
- Fullscreen photo view (`F`, `Esc`).
- Labels persist in `.flowcull.json` next to the photos.
- Export picks (raw, JPEG or both) to a folder, never overwriting: rename or skip existing files.
- Remove rejects to the recycle bin or delete them permanently, after confirmation.
- Parallel thumbnail generation on folder open; previews prefetched around the current photo.
- Dark theme; application icon on all platforms.
- Installers: NSIS and MSI (Windows x64), NSIS (Windows ARM64), `.deb` and AppImage (Linux
  x64), universal `.dmg` (macOS), plus portable Windows zips.

[Unreleased]: https://github.com/RalfG/FlowCull/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/RalfG/FlowCull/releases/tag/v0.1.0
