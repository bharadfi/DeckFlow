<div align="center">

<img src="assets/brand/deckflow-logo.png" alt="DeckFlow" width="150">

# DeckFlow

### Fast, private presentations for Windows and Linux.

Design slides, add animation and present full screen. Everything runs on your own computer: no account, no telemetry, no cloud.

<br>

[![Download for Windows](https://img.shields.io/badge/Download-Windows%20x64-f26b1d?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/bharadfi/DeckFlow/releases/latest)
[![Download for Linux](https://img.shields.io/badge/Download-Linux%20x64-1f2937?style=for-the-badge&logo=linux&logoColor=white)](https://github.com/bharadfi/DeckFlow/releases/latest)

![Version](https://img.shields.io/badge/version-0.20.0-f26b1d?style=flat-square)
![Written in Rust](https://img.shields.io/badge/written%20in-Rust-b7410e?style=flat-square&logo=rust&logoColor=white)
![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-2e7d32?style=flat-square)
![Privacy](https://img.shields.io/badge/no%20account-no%20telemetry-1f2937?style=flat-square)

<br>

<img src="docs/images/deckflow-hero.png" alt="DeckFlow showing the editor" width="92%">

</div>

<br>

## Why DeckFlow

<table>
<tr>
<td width="33%" valign="top">

### ⚡ Fast
A native Rust application. Decks open quickly and the editor stays responsive.

</td>
<td width="33%" valign="top">

### 🔒 Private
Your presentations never leave your PC. No account, no tracking, no cloud processing.

</td>
<td width="33%" valign="top">

### 🎬 Present
Slide show with notes, animations and transitions, a slide sorter, sections and themes.

</td>
</tr>
<tr>
<td valign="top">

### 🗂️ Many formats
Opens and saves PowerPoint presentations, templates and shows; opens older PowerPoint files.

</td>
<td valign="top">

### 🖼️ Export
Export to PDF (slides, notes pages, handouts), images and more.

</td>
<td valign="top">

### 🤖 Scriptable
A command-line tool inspects and converts decks with no window, for scripts and AI assistants.

</td>
</tr>
</table>

<br>

## A look inside

<table>
<tr>
<td width="50%"><img src="docs/images/deckflow-dark.png" alt="Dark mode"><br><sub><b>Dark mode</b></sub></td>
<td width="50%"><img src="docs/images/deckflow-sorter.png" alt="The slide sorter"><br><sub><b>The slide sorter</b></sub></td>
</tr>
</table>

<br>

## File types

| Kind | Extensions | What DeckFlow does |
|---|---|---|
| PowerPoint presentation | `.pptx` | open and save |
| PowerPoint macro-enabled presentation | `.pptm` | open (saves as `.pptx`; macros are not kept or run) |
| PowerPoint template | `.potx`, `.potm` | open (`.potx` also saves) |
| PowerPoint show | `.ppsx`, `.ppsm` | open (`.ppsx` also saves) |
| PowerPoint 97-2003 | `.ppt`, `.pot`, `.pps` | open (save as `.pptx`) |
| Office theme | `.thmx` | apply as a theme |
| DeckFlow presentation | `.deckcraft` | open and save (the native format) |
| PDF, images, outline, RTF, text | `.pdf`, `.png`, `.jpg`, `.gif`, `.rtf`, `.txt`, `.md` | export |

<br>

## Download

Get the newest installers from the **[Releases page](https://github.com/bharadfi/DeckFlow/releases/latest)**.

<details>
<summary><b>🪟 Windows (x64)</b></summary>

1. Download `deckflow-<version>-windows-x64.msi`.
2. Run it and choose where to install (for you only, or for everyone on the PC).
3. Windows may say **Unknown publisher**. The installer is signed with the author's own certificate, not one from a public authority. Check the SHA-256 in the release notes against the file, then choose *More info*, *Run anyway*.

</details>

<details>
<summary><b>🐧 Linux (x64): Ubuntu, Zorin OS, Debian, Mint and relatives</b></summary>

**`.deb` package** (recommended for Zorin OS and Ubuntu):

```bash
sudo apt install ./deckflow-<version>-linux-x86_64.deb
```

**AppImage** (any distribution, no install):

```bash
chmod +x deckflow-<version>-linux-x86_64.AppImage
./deckflow-<version>-linux-x86_64.AppImage
```

</details>

<details>
<summary><b>⌨️ Command line</b></summary>

The installers include `deckcraft-cli`:

```bash
deckcraft-cli --help
```

</details>

<br>

## Staying up to date

*Help ▸ Check for updates* looks at this project's own [releases](https://github.com/bharadfi/DeckFlow/releases) and offers a newer version. DeckFlow asks GitHub for the newest release when it starts and sends no personal data.

<br>

## Build it yourself

```bash
git clone https://github.com/bharadfi/DeckFlow.git
cd DeckFlow
cargo build --release -p deckcraft -p deckcraft-cli
```

More in [docs/deckflow.md](docs/deckflow.md).

<br>

## About

DeckFlow is made by **FBH**. It is built on the open-source [DeckCraft](https://github.com/storytold/deckcraft) project, whose licences and copyright notices are kept in [NOTICE](NOTICE), [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE). Third-party fonts, icons and libraries and their licences are listed in [ATTRIBUTION.md](ATTRIBUTION.md).

DeckFlow is released under **MIT OR Apache-2.0**.

<div align="center">
<br>
<sub>Made by FBH · Fast · Private · Open source</sub>
</div>
