# FlowCull

Ultra fast photo culling of raw/JPEG pairs. One job, no nonsense — *geen flauwekul*.

Free, open-source desktop app for Windows, Linux and macOS. Pick or reject with one key or
swipe, then export the keepers and trash the rest. Shows Fujifilm RAF, Nikon NEF, Canon CR2/CR3,
Sony ARW, DNG and other raw formats through their embedded previews, so nothing waits on raw
decoding.

![FlowCull window: large preview, sidebar with pick/reject counts, filmstrip](https://raw.githubusercontent.com/RalfG/FlowCull/main/docs/screenshot.webp)

## Install

Package managers:

```sh
winget install RalfG.FlowCull     # Windows
scoop install extras/flowcull     # Windows, portable
cargo install flowcull            # any platform, builds from source (Rust 1.95 or newer)
```

Or download the installer or portable build for your platform from the
[latest release](https://github.com/RalfG/FlowCull/releases/latest):

| Platform | Files |
| --- | --- |
| Windows x64 | `*_x64-setup.exe` (installer), `*_x64_en-US.msi`, `*_x64-portable.zip` |
| Windows ARM64 | `*_arm64-setup.exe`, `*_arm64-portable.zip` |
| Linux x64 | `*_amd64.deb`, `*_x86_64.AppImage` |
| macOS (Intel and Apple silicon) | `*_universal.dmg` |

The builds are not code-signed, so the first start needs one extra step:

- **Windows** shows a SmartScreen warning. Click *More info*, then *Run anyway*.
- **macOS** refuses to open the app ("damaged" or "cannot be opened because the developer
  cannot be verified"). Either right-click the app and choose *Open*, or remove the quarantine
  flag once:

  ```sh
  xattr -dr com.apple.quarantine /Applications/FlowCull.app
  ```

- **Linux** AppImage: `chmod +x` the file if your file manager did not keep it executable.

## Usage

Start `flowcull`, open a folder (Ctrl+O), then:

| Key | Action |
| --- | --- |
| `P` | Pick |
| `X` | Reject |
| `U` | Unlabel |
| `←` / `→` | Previous / next photo |
| `Home` / `End` | First / last photo |
| `F` / `Esc` | Toggle fullscreen (photo only) |
| `Ctrl+O` | Open folder |

Swipe on touch screens: left/right to navigate, up to pick, down to reject, same direction
again to undo. A folder can also be passed on the command line: `flowcull /path/to/photos`.

Labels are saved to `.flowcull.json` in the photo folder, so a culling session can be resumed.
**Export picks** copies the raw, the JPEG or both of every picked photo to a chosen folder.
**Remove rejects** moves all files of rejected photos to the recycle bin, or deletes them permanently.

## Supported formats

Raw files are displayed through the full-size JPEG preview that the camera embeds in them, with
no raw decoding libraries. The preview shows the camera's own rendering; on some cameras it is
smaller than full resolution. A raw and a JPEG with the same file name are one photo.

| Brand | Extensions |
| --- | --- |
| Fujifilm | `.raf` |
| Nikon | `.nef`, `.nrw` |
| Canon | `.cr2`, `.cr3`, `.crw` |
| Sony | `.arw`, `.srf`, `.sr2` |
| Adobe / Leica / others | `.dng` |
| Olympus / OM System | `.orf` |
| Panasonic / Leica | `.rw2`, `.rwl`, `.raw` |
| Pentax | `.pef` |
| Samsung | `.srw` |
| Hasselblad | `.3fr`, `.fff` |
| Phase One / Leaf / Mamiya | `.iiq`, `.mef`, `.mos` |
| Sigma | `.x3f` |
| Minolta, Kodak, Epson | `.mrw`, `.kdc`, `.dcr`, `.erf` |
| JPEG | `.jpg`, `.jpeg` |

Tested on Fujifilm RAF. The other formats are detected by extension and expected to work
through their embedded preview; if one does not show, please
[open an issue](https://github.com/RalfG/FlowCull/issues) with the camera model.

## Alternatives

FlowCull only culls. If you need more, these do a fine job:

Free and open source:

- [digiKam](https://www.digikam.org/), [darktable](https://www.darktable.org/) and
  [RawTherapee](https://www.rawtherapee.com/) – photo management and raw development, with
  culling as one step of a larger workflow.
- [LightCraft](https://github.com/storytold/lightcraft) and
  [RapidRAW](https://github.com/CyberTimon/RapidRAW) – newer Rust raw editors with a library
  view, flags and ratings.
- [QuickRawPicker](https://github.com/RawLabo/QuickRawPicker) – raw culling tool with
  histogram and focus checks.
- [XnView MP](https://www.xnview.com/en/xnviewmp/) – free (closed source) general-purpose image
  viewer and browser with rating support.

Commercial:

- [Photo Mechanic](https://home.camerabits.com/) – the professional standard for ingest,
  culling and captioning.
- [FastRawViewer](https://www.fastrawviewer.com/) – culling with true raw decoding, histograms
  and focus peaking.
- [Narrative Select](https://narrative.so/select) and [AfterShoot](https://aftershoot.com/) –
  AI-assisted culling for high-volume shoots.
- [Adobe Lightroom](https://www.adobe.com/products/photoshop-lightroom.html) and
  [Capture One](https://www.captureone.com/) – full raw editors with built-in flagging.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the project's aim, scope and workflow.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
