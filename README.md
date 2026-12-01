# FlowCull

Ultra fast photo culling of raw/JPEG pairs. One job, no nonsense — *geen flauwekul*.

![FlowCull window: large preview, sidebar with pick/reject counts, filmstrip](docs/screenshot.webp)

## Install

Download the binary for your platform from the
[latest release](https://github.com/RalfG/FlowCull/releases/latest), or build from source
(Rust 1.95 or newer):

```sh
cargo install --path .
```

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

## How raw files are shown

Raw files are displayed through the full-size JPEG preview that the camera embeds in them. This
works for all mainstream raw formats (Fuji RAF, Nikon NEF, Canon CR2/CR3, Sony ARW, DNG, Olympus
ORF, Panasonic RW2, Pentax PEF, …) without any raw decoding libraries and makes loading fast. The
preview shows the camera's own rendering, and on some cameras it is smaller than full resolution.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the project's aim, scope and workflow.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
