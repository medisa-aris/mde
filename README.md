# mde

A small, fast, native Markdown editor for macOS and Windows, written in Rust.

## Build and run

macOS:

    ./scripts/bundle.sh
    open target/release/mde.app

Windows:

    cargo build --release
    target\release\mde.exe samples\demo.md

From the terminal on either platform: `cargo run --release -- samples/demo.md`

Use a release build for editing. Both panes lay out their visible text on every
frame, which costs a couple of milliseconds optimized but ten or more in a debug
build, so `cargo run` without `--release` scrolls and types noticeably slower.

## Using it

On macOS the commands are in the system menu bar. On Windows they are drawn in
the window header as File / Edit / View / Help, below the native title bar. The
header also holds the Editor / Split / Preview switch and the theme menu, and a
tab bar appears once a second file is open.

## Shortcuts

Cmd on macOS, Ctrl on Windows.

| Keys | Action |
|------|--------|
| Cmd/Ctrl+1 / 2 / 3 | Editor / Split / Preview |
| Cmd/Ctrl+N / O | New / Open |
| Cmd/Ctrl+S / Shift+Cmd/Ctrl+S | Save / Save As |
| Cmd/Ctrl+W / Q | Close tab / Quit |
| Cmd/Ctrl+F | Find |
| Cmd/Ctrl+G / Shift+Cmd/Ctrl+G (or F3 / Shift+F3) | Next / previous match |
| Esc | Close the find bar |

## Rendering

The UI is drawn with egui over wgpu, so it uses Metal on macOS and OpenGL on
Windows, with DirectX 12 as a fallback. Set `WGPU_BACKEND` (`dx12`, `gl`,
`vulkan`, `metal`) to override the choice.

On Windows the app prefers the low-power GPU, because starting DirectX 12 on the
high-performance one fails on some multi-GPU machines. Set
`WGPU_POWER_PREF=high` to override it.

## Known limits

- The editor is custom-built and does not publish its text to the platform's
  accessibility APIs, so VoiceOver and Narrator cannot read it, and tools that
  insert text that way will not work.
- Right-to-left text is not supported in the editor.
- A single extremely long line (hundreds of KB without a break) is still slow.
- Double-clicking a file in Finder or Explorer does not open it yet; use Open or
  drag and drop.
- Quitting from the Dock menu or logging out may skip the unsaved-changes prompt.
- The controls are drawn by the app to resemble each platform; they are not the
  system's own widgets.
- No replace (find only), folder sidebar, export or math.

## Development

    cargo test
    cargo clippy --all-targets
    cargo test --release perf -- --ignored --nocapture   # timings
    MDE_PERF=1 cargo run --release -- file.md            # live timings

`MDE_PERF=1` logs the first frame, each keystroke frame, each scroll frame and
each background parse to stderr.

To time scrolling on a real document, headlessly:

    MDE_SCROLL_FILE=path/to/file.md cargo test --release scroll -- --ignored --nocapture

It reports median and worst frame times per view while wheel-scrolling. Add
`MDE_SCROLL_NOTABLES=1` to replace table rows with plain text, to separate the
cost of tables from the rest of the layout. Run it without `--release` to see
what a debug build costs.

The Windows release build is a GUI-subsystem binary, so it has no console:
redirect stderr to a file to see the timings
(`mde.exe file.md 2> perf.txt`). Debug builds print to the terminal normally.
