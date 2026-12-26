<div align="center">

<img src="assets/logo.svg" alt="" width="88" height="88" />

# MDpeek

**Read, write and review Markdown in native desktop windows.**

[Website](https://sanketpatel32.github.io/Mdpeek/) · [Download for Windows](https://github.com/sanketpatel32/Mdpeek/releases/download/v5.1.0/mdpeek-5.1.0-setup.exe) · [Portable Windows, Linux and Intel Mac](https://github.com/sanketpatel32/Mdpeek/releases/latest) · [Keyboard shortcuts](#keyboard-shortcuts)

</div>

![MDpeek in Split mode with a pinned field guide, outline, source and live preview](.github/assets/mdpeek-split.png)

## Desktop workspace

MDpeek uses a bundled Solid 2 interface and native libghostty-vt terminal. The graphics layer uses WebGPU when available and falls back to Canvas. Install the WebView2 Runtime on Windows or WebKitGTK 4.1 on Linux. On macOS the app uses the system WebView.

Use Ctrl+P to find a file, Ctrl+F to search the current text and Ctrl+Shift+F to search a folder. Switch Spaces without closing live shells or discarding drafts. Save untitled notes before quitting. When another program edits an open file, compare the versions before replacing either one.

Launch with `--classic` for the previous GPUI interface, including workspace replace, image markup and document navigation history. The screenshots below and some advanced workflows describe that interface.

### Tools in the default interface

Open **Commands** with `Ctrl+Alt+P` and type a name or initials. Open Settings with `Ctrl+,` to search preferences or assign extra shortcuts.

- **Find and replace** opens with `Ctrl+H`. Use the arrow keys to choose a match and Enter to jump. Replace All includes matches beyond the first 200 shown. Regex replacements support numbered captures such as `$1`.
- **Tabs** can be dragged or moved with Alt+Shift+Left or Right while a tab has focus. Double-click to pin. Preview text with Alt+Enter in Quick Open. **Open second pane** keeps another document editable beside the current one.
- **Recover drafts** opens local backups as unsaved copies. Text edits are backed up in the webview data store after a short pause. Saving or explicitly discarding a draft clears that backup. Backups can contain sensitive text. PDF annotations still require Save copy.
- **Task inbox** searches Markdown in up to 1,000 files. Add `!high` or `@due(2027-01-15)` to task text to filter it. **Daily calendar** can carry yesterday’s open tasks into a new note. **Browse templates** supports favorites and editable placeholders such as `{{client}}`.
- **Personal dictionary** can check a document with a local word list or a Hunspell language pack. Choose the spelling language in Settings. The first check downloads the selected pack from jsDelivr or LibreOffice on GitHub. MDpeek verifies it and checks the text locally. Remove a pack in the same dialog. Packs are refreshed after 90 days.
- **Use separate settings** in Settings keeps the theme, writing goal, language, editor, toolbar and sidebar preferences for one Space. Disable it to use shared defaults again. Update, save and history policies stay global.
- **Vim editing** enables CodeMirror Vim in the main editor. Use motions and counts, operators such as `ciw`, visual selections, registers, search and `:w`. Large documents open in a viewport-based editor. The preview reuses Markdown fragments and keeps the current heading visible. Documents with reference definitions or raw HTML use whole-document preview parsing for consistency.
- **Print preview** saves named presets for typography, heading color and page breaks. Choose a preset before printing or exporting HTML.
- **Git changes on disk** compares a saved file with HEAD using the installed Git executable. **Connections** lists backlinks and possible mentions of the filename. **Version history** shows a timeline and separate changed sections. Restore one change or a paragraph by position. Review the result before applying it.
- **Terminal tools** searches a snapshot of the terminal buffer, limited to the last 2 MiB. Saved commands stay on this device and are pasted without pressing Enter. Never save secrets as commands. Shell profiles apply to new terminals. Closing the window keeps active shells and unsaved work running in the background. Launch MDpeek without a file to reconnect to the same window. Turn this off in **Terminal tools** or use **Quit MDpeek** (Ctrl+Q) to end the shells. Closing a window with no live shell still exits normally. After a full quit or reboot, MDpeek restores the saved layout and folders without replaying commands.
- **Revise selection with AI** sends the selected text, model and instruction only when you press Send. Use a chat completions URL on localhost or HTTPS. A supplied key goes to that endpoint for the request and is not saved. Check the destination and preview the proposed edit before applying it.
- **Manage text extensions** installs local JSON commands. Review the script and uncheck unwanted permissions before installation. Scripts run in an isolated QuickJS instance with time and memory limits. They can read granted selection, document or tab-name data, propose edits or new notes, and show reports or messages. No native commands, file handles or network access are provided. Remove a command in the same dialog to revoke it.
- Folder search uses a local index of file paths, timestamps and short text fingerprints for up to 10,000 files of up to 512,000 bytes. Searches verify matches against disk. MDpeek discards stale indexes after 30 days and keeps at most eight at startup.
- The Windows updater builds a signed installer from the installed program and a compressed patch. It verifies the result before launch and falls back to the full signed download for a different base or a damaged patch. Older clients use the regular installer for their first upgrade. No extra installer copy is kept in the installation directory.

## Make room for the document## Make room for the document

MDpeek opens Markdown in a centered 820 px column on a fresh install. Existing page width choices are preserved. The current view in the top bar opens a menu with **Edit**, **Split** and **Preview**. Use **Aa** for formatting, or **…** for file and workspace actions. Drag the divider in Split to give either side more space. The panes stack when the window gets narrow.

- Open the view menu and choose **Full**, **Standard** (820 px) and **Wide** (1020 px). MDpeek remembers your choice. Choose Full to use the available width.
- Pin a file from **…** or its tab menu to keep it above the folder tree, even after closing the tab. Hover a pin to distinguish files with the same name.
- Use **F11** to read or **Ctrl+Shift+Enter** to write with the header hidden. Focus opens the editor even from Preview. Press **Esc** to return to your previous layout.
- Type `/` on a new Markdown line, then narrow the menu with a word like `table` or `task`. Press Enter to insert the block.
- Pick an item under **Open tasks** to jump to its line. Tick it in Preview to update the Markdown and remove it from the list. Nested tasks count, examples inside code fences stay out.
- Select the sidebar progress count to review completed tasks. Select it again to return to the outline. The copy button puts open task titles on the clipboard as a flat Markdown checklist.

[Full-width preview](.github/assets/mdpeek-preview.png) · [Narrow window](.github/assets/mdpeek-narrow.png) · [Release notes](CHANGELOG.md)

## Work with local files

**Organize a project.** Open a folder with `Ctrl+Shift+E`, find files with `Ctrl+P`, search their contents with `Ctrl+Shift+F` and open today's daily note with `Ctrl+Shift+D`. Named Spaces remember folders, tabs and terminal layouts. The sidebar button reveals the outline and unfinished tasks. Hover the word count for more statistics. Relative Markdown links and `[[wiki links]]` open local notes.

**Write and revise.** Start from a meeting, daily note or project template. Edit tables with `Ctrl+Alt+M`, check links with `Ctrl+Alt+I` and use the command palette for version history, text transformations and exports. Markdown supports task lists, callouts, frontmatter, images, basic Mermaid flowcharts and simplified math. Export HTML, plain text or a simple PDF.

**Keep references nearby.** Open code, text, JSON, CSV, TSV, XLSX, images and PDFs in tabs. Format JSON, inspect spreadsheets, mark up images or open a terminal beside the document. XLSX is read-only.

**Choose what persists.** Settings (`Ctrl+,`) control autosave, local Markdown history, word wrap, line numbers and updates. Installer-based Windows builds check for signed updates by default. Session restore remembers saved files, positions and Markdown view modes. Save untitled notes before quitting.

## Work with text and JSON

Open a file or choose **New text file** or **New JSON file** from the command palette. The **Text** and **JSON** menus show the file encoding and line endings, with controls for word wrap, line numbers and zoom. MDpeek preserves UTF-8, UTF-8 with BOM, and BOM-marked UTF-16 LE and BE files, including Windows line endings.

Use the sidebar to jump between paragraphs or JSON keys. It lists up to 150 entries and follows four levels of JSON nesting. Choose **Validate JSON** to jump to the first error. **Format JSON** and **Minify JSON** change whitespace while preserving duplicate keys, key order, escapes and exact numbers. Save when you're ready.

## Draw with an AI agent

Choose **New Excalidraw** from the **+** menu to open a blank drawing. Click **Save drawing…** or press `Ctrl+S` to choose a file before connecting an agent. You can also open an existing `.excalidraw` file. The active tab follows changes on disk. Zoom with `Ctrl++` and `Ctrl+-`, scroll to explore, and press `Ctrl+0` to fit the scene.

1. Click **Copy MCP config** in the drawing toolbar. Add the copied server entry to an MCP client that supports local stdio servers. Keep any other server entries in your configuration.
2. Enable the server in your client. It starts MDpeek with `--draw-mcp` and the selected file path. The connection stays scoped to that file even if you switch tabs. Stop the server in the client to disconnect.
3. Ask the agent to “Read the scene, then draw a client, an arrow and a database in three separate steps.” The agent can use `read_scene` to inspect the file and `draw` to add, move, restyle or remove elements. Each successful call saves immediately. Use one writer at a time.

Agents with shell access can also use the executable directly. Here is a PowerShell example with the executable in the current folder.

```powershell
& .\mdpeek.exe --draw board.excalidraw create | Out-Host
& .\mdpeek.exe board.excalidraw
'{"elements":[{"id":"box","type":"rectangle","x":20,"y":20,"width":160,"backgroundColor":"#a5d8ff"},{"id":"title","type":"text","x":65,"y":45,"text":"Client"}]}' | .\mdpeek.exe --draw board.excalidraw draw | Out-Host
'{"elements":[{"id":"box","x":60},{"id":"title","x":105}]}' | .\mdpeek.exe --draw board.excalidraw draw | Out-Host
& .\mdpeek.exe --draw board.excalidraw read | Out-Host
```

Use stable IDs. Supply a type for new elements and only changed fields for updates. Use `{"delete":["box","title"]}` to remove elements. Supported drawing tools include rectangle, ellipse, diamond, text, line, arrow and freedraw. Lines, arrows and strokes take relative points such as `[[0,0],[120,-40]]`. A batch accepts up to 512 changes.

MDpeek previews [Excalidraw version 2 scenes](https://docs.excalidraw.com/docs/codebase/json-schema) up to 16 MiB using [excalidraw-render](https://github.com/sagikazarmark/excalidraw-render). A malformed update leaves the last successful preview visible with an error. Use Excalidraw for manual drawing, binding connectors and advanced editing. Some fonts and effects may look different.

## Annotate a PDF

Open a PDF from the explorer, **Open File**, or **Quick Open**. Use **Draw** for freehand lines, **Highlight** to drag over an area, or **Note** to put a comment on the page. **Undo** removes the latest annotation on the current page. **Save copy** writes a separate PDF with the annotations and preserves the original. Use the arrow keys or **Page Up** and **Page Down** to change pages, and press **N** in the viewer to add a note at the center of the page.

Pages fill the available width by default. Select **Fit page** to see the whole sheet or **Fit width** to return to full width. Zoom with **+** and **−**. MDpeek redraws the page for your display scale after you zoom or resize, with a six-megapixel limit per page.

MDpeek renders one page at a time and frees the page image when you switch tabs. The viewer supports unencrypted PDFs up to 64 MiB.

## Build and run

Use stable Rust with `rustfmt` and `clippy`, Node.js 24 and the [platform prerequisites](CONTRIBUTING.md). Build the bundled Solid 2 interface first. On Debian or Ubuntu, install the same system libraries as CI.

```bash
rustup component add rustfmt clippy
sudo apt-get update
sudo apt-get install -y libxkbcommon-x11-dev libwayland-dev libxkbcommon-dev libfontconfig-dev libwebkit2gtk-4.1-dev libgtk-3-dev
npm --prefix ui ci
npm --prefix ui run build
```

```bash
cargo run -p mdpeek
```

Run checks:

```bash
cargo fmt --check
cargo clippy --locked -p mdpeek -- -D warnings
cargo test --locked -p mdpeek
cargo build --locked --release -p mdpeek
```

Open files or folders directly:

```bash
cargo run -p mdpeek -- README.md path/to/workspace
```

## Keyboard shortcuts

| Action | Shortcut |
| --- | --- |
| New document tab | `Ctrl+N` or `Ctrl+T` |
| Open file | `Ctrl+O` |
| Quick open | `Ctrl+P` |
| Command palette | `Ctrl+Alt+P` |
| Toggle terminal | `Ctrl+Shift+Backtick` |
| Terminal copy / paste | `Ctrl+Shift+C` / `Ctrl+Shift+V` (`Cmd+C` / `Cmd+V` on macOS) |
| Workspace search | `Ctrl+Shift+F` |
| Find in file | `Ctrl+F` |
| Workspace replace (classic) | `Ctrl+Shift+R` |
| Insert snippet | `Ctrl+Shift+S` |
| Edit table at cursor | `Ctrl+Alt+M` |
| Go to line | `Ctrl+G` |
| Duplicate line | `Ctrl+D` |
| Move line up/down | `Alt+Up` / `Alt+Down` |
| Join line with next | `Ctrl+J` |
| Bold / italic / inline code / link | `Ctrl+B` / `Ctrl+I` / ``Ctrl+` `` / `Ctrl+K` |
| Strikethrough / quote | `Ctrl+Shift+X` / `Ctrl+Shift+.` |
| Zoom in | `Ctrl++` or `Ctrl+=` |
| Zoom out | `Ctrl+-` or `Ctrl+Shift+-` |
| Reset zoom to 100% | `Ctrl+0` |
| Document back/forward | `Alt+Left` / `Alt+Right` |
| Settings | `Ctrl+,` |
| Daily note | `Ctrl+Shift+D` |
| Check links | `Ctrl+Alt+I` |
| Open folder | `Ctrl+Shift+E` |
| Save | `Ctrl+S` |
| Save as | `Ctrl+Alt+S` |
| Close tab | `Ctrl+W` or `Ctrl+F4` |
| Reopen closed tab | `Ctrl+Alt+T` |
| Edit/preview Markdown | `Ctrl+E` |
| Sidebar | `Ctrl+B` when the editor is not focused |
| Reading mode | `F11` |
| Focus mode | `Ctrl+Shift+Enter` |
| Typewriter scrolling | `Alt+Shift+T` (`Ctrl+Cmd+T` on macOS) |
| Reload | `Ctrl+R` |
| Theme | `Ctrl+Shift+L` |
| Export HTML/text/PDF | `Ctrl+Shift+H` / `Ctrl+Shift+T` / `Ctrl+Shift+P` |
| Next tab | `Ctrl+Tab` or `Ctrl+Page Down` |
| Previous tab | `Ctrl+Shift+Tab` or `Ctrl+Page Up` |
| Quit | `Ctrl+Q` or `Alt+F4` |

## Credits and contributing

Built with Rust, Solid 2 and [GPUI Kit](https://gpui-kit.com/). The slash menu and pinned notes take inspiration from [Quiet](https://github.com/s1dashu/quiet-md).

[Contributing guide](CONTRIBUTING.md) · [MIT license](LICENSE)
