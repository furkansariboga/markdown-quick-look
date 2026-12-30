<img src="docs/icon.png" width="128" alt="">

# Markdown Quick Look

Select a Markdown file in Finder, press Space, and read it as it is meant to look.
Free and open source, for macOS 10.15 and later.

![The same Markdown file in light and in dark mode](docs/preview.png)

[Türkçe](README.tr.md)

## What it shows

- Headings, lists, quotes, links, strikethrough and `:emoji:` names
- Tables with alignment, task lists, footnotes
- Alerts: `> [!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, `[!CAUTION]`
- Code with colors, for about 50 languages and file formats
- Math: `$…$`, `$$…$$` and `math` blocks, in LaTeX notation
- Mermaid diagrams, for example flowcharts, sequence, class, state and Gantt charts
- YAML front matter as a small table
- Pictures that are next to the document
- Common HTML such as `<details>`, `<kbd>`, `<sub>` and centered blocks

It follows light and dark mode. Pinch to zoom. Finder also gets thumbnails that
show the start of the text.

The app window can search the text: click the magnifying glass at the top right (macOS 11
or later).

Files: `.md` `.markdown` `.mdown` `.mkd` `.mkdn` `.mkdown` `.mdwn` `.mdtxt` `.mdtext`,
in UTF-8, UTF-16 and older encodings such as Windows-1254.

## Install

Needs macOS 10.15 or later. One app runs on both Intel and Apple Silicon Macs.

### With Homebrew

```bash
brew install --cask furkansariboga/tap/markdown-quick-look
```

```bash
open "/Applications/Markdown Quick Look.app"
```

Open the app once, as above. This tells macOS about the Quick Look extension.
Homebrew does not run on macOS 10.15. There, use the zip.

The app is ad hoc signed and not notarized. The
[cask](https://github.com/furkansariboga/homebrew-tap) removes the quarantine mark
of the download from this app, so Gatekeeper does not check it. If you do not want
this, use the zip.

To update:

```bash
brew upgrade --cask markdown-quick-look
```

**Open the app once after each upgrade too.** Until then the preview may not work.

To uninstall:

```bash
brew uninstall --cask markdown-quick-look
```

### With the zip

1. Download `MarkdownQuickLook-….zip` from the [releases](../../releases) and open it.
2. Move **Markdown Quick Look** to your Applications folder.
3. Open the app once. This tells macOS about the Quick Look extension.
4. Select a Markdown file in Finder and press Space.

The app is ad hoc signed and not notarized, because that needs a paid Apple account.
If macOS refuses to open it, choose **Open Anyway** in System Settings > Privacy &
Security, or run this in Terminal:

```bash
xattr -dr com.apple.quarantine "/Applications/Markdown Quick Look.app"
```

## If another preview appears

New macOS versions have a simple Markdown preview of their own, and other apps can
bring one too. When there are several, macOS picks one. To choose this one:

```bash
pluginkit -e use -i io.github.furkansariboga.MarkdownQuickLook.Preview
```

To undo that:

```bash
pluginkit -e default -i io.github.furkansariboga.MarkdownQuickLook.Preview
```

You can also turn the extension on and off in System Settings, in the list of Quick
Look extensions. If nothing changes, restart Quick Look with `qlmanage -r`.

## Pictures

Quick Look only hands over the Markdown file. To show the pictures next to it, the
preview extension may also read files in your home folder and on other volumes. It
cannot write anything. It only reads a file when all of this is true:

- the document names it as a picture,
- its content is a picture, whatever its name is,
- it is inside the same Git repository, or else in your home folder or on the same
  volume. Links in the file system that lead outside do not count.

If the document is in Documents, Desktop, Downloads or on another volume, macOS asks
once whether the app may read that folder. The text appears without waiting for your
answer. If you refuse, only the pictures are missing.

## Privacy and safety

Nothing is loaded from the internet. Pictures from the web, such as badges, are shown
as a small label with their description.

- HTML in the file goes through a sanitizer. JavaScript is off.
- The page may only load what the app itself hands to it. The app says so in a
  Content-Security-Policy and in WebKit's own block rules.
- The page does not contain the addresses of links. In Quick Look, only links inside
  the document work. In the app, a click opens the browser.
- Diagrams and SVG files are shown as pictures, so nothing in them can run.

macOS only starts WebKit in an extension that has the permission for outgoing
connections (`com.apple.security.network.client`), so the preview extension has it.
The tests run a local server and show a hostile file that tries to reach it in many
ways: it gets no connection.

## Limits

- A file over 1 MB is shown up to that point, with a note.
- Diagrams have a time limit. One that is too large or not understood is shown as code.
- A formula that is not understood is shown as text.
- Wiki links and extensions of particular note apps are shown as plain text.
- Links to other local files do not open.
- macOS 10.15 is the build target, but no test has run on such a machine yet. The older
  WebKit there may show formulas and some details differently. Reports are welcome.

## Build

Needs Xcode, Rust 1.96 or later (with `rustup`) and CMake.

```bash
rustup target add aarch64-apple-darwin x86_64-apple-darwin
```

```bash
scripts/build.sh
```

This builds, runs the tests, and writes the app and the zip to `dist/`. The first
build takes about ten minutes. `scripts/install.sh` installs that app for your user
account. `scripts/uninstall.sh` removes it.

| Folder | What it holds |
| --- | --- |
| `core/` | Reads Markdown and makes a safe page, in Rust |
| `mac/` | App, preview extension and thumbnail extension, in Objective-C++ |
| `packaging/icon/` | The app icon; `scripts/make-icon.sh` makes it |
| `tests/` | Samples, and tests of the web view and the scripts |

## Contact

Report problems in the [issues](../../issues), or write to furkansaribogaci@gmail.com.

## License

[MIT](LICENSE). The app contains Rust libraries under MIT, Apache 2.0, BSD, Zlib,
Unicode and Mozilla Public License 2.0 terms. Their full texts are in
[third_party/NOTICES.md](third_party/NOTICES.md) and in the app, under **About Markdown
Quick Look**. The colors for code, the page style and the icon were made for this app.
