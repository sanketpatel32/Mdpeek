# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [5.1.1] - 2026-12-27

- Closing a window with a running terminal keeps the session alive. Launch MDpeek without a file to reconnect. Turn this off in Terminal tools or use Ctrl+Q to quit.
- Future Windows updates can reuse the installed executable to download a smaller patch. The updater verifies the reconstructed installer and falls back to the full download when needed. Upgrading from v5.1.0 uses the regular installer and removes the old installer cache.

## [5.1.0] - 2026-12-27

- Review a version timeline, restore individual changes and keep section headings visible as you scroll.
- Use Vim motions, operators and visual mode. Large files render the visible editor region and reuse unchanged preview blocks.
- Keep settings per Space, save named print presets and check spelling with eight optional dictionary packs.
- Run local extension commands with individual permissions. Detach the window and reopen MDpeek to reconnect to running shells.
- Reuse the workspace search index, expire old caches and apply verified Windows installer patches when a matching base is available.
- Added native and interface coverage comparisons, persistent light and dark screenshots and a live local model test.

## [5.0.0] - 2026-12-26

- Search commands by initials. Drag tabs, pin them, preview a file with Alt+Enter in Quick Open, or open a second editor pane.
- Use Ctrl+H for regex, whole-word and case-sensitive replacements with a preview and undo. Recover local drafts as unsaved copies after a crash.
- Turn on live Markdown formatting, rearrange paragraphs, paste formatted text and spreadsheets, resize images, and track a daily writing goal.
- Filter open tasks by priority or deadline. Browse templates, daily notes, drawings, backlinks and possible unlinked mentions.
- Compare local Git changes and saved versions, restore individual paragraphs, and preview print themes and chapter breaks.
- Search PDF text, bookmark pages, manage annotations, sort spreadsheets, and search or reuse terminal commands.
- Customize themes, shortcuts, Spaces, spelling and the toolbar. Optional selection editing supports local models or an HTTPS chat completions endpoint. No model is contacted automatically.
- Folder scans run in the background. Inactive media tabs load on demand. The Windows updater can reuse cached installer blocks and still verifies the complete installer signature.

## [4.8.0] - 2026-12-26

- Filter version history by date or size, compare a saved version with the current document, and open it as a separate copy.
- Search backlinks and missing local links, then jump straight to the matching line.
- Create and rename spaces or save a template with inline feedback on invalid and duplicate names.
- Use Ctrl+G to see the available line range before jumping. Folder search now shows loading, empty and error messages.

## [4.7.0] - 2026-12-26

- Find preferences by group in Settings and search keyboard shortcuts by name.
- Switch between cleaner tabs without numbered prefixes on untitled files. Tabs stay separate in narrow windows.
- Open a blank Excalidraw canvas immediately and choose a file location when you save.
- Use simpler file menus and a sidebar that shows Outline and Tasks only for Markdown documents.
- Keep newer edits when a save retry or reload is still in progress. Markdown, code and CSV files now retain their original Unicode encoding and Windows line endings.
- Move selected lines to the end of a file without losing the selection. In the classic preview, checking a task after a wiki link now updates the correct line.
- Folder scans skip symbolic links to avoid loops and results outside the workspace. Saving a file opened through a symbolic link preserves the link.

## [4.6.0] - 2026-12-26

- Switch files in compact tabs with Phosphor icons and an integrated Windows title bar. Use the tab menu to locate long or duplicate filenames.
- Browse a folder tree and switch directly between Edit, Split and Preview. Ctrl+F searches the current file, Ctrl+P finds files and Ctrl+Shift+F searches the folder.
- Save changes before closing and compare conflicting disk edits before choosing which version to keep.
- Use a bundled Solid 2 workspace, native libghostty-vt terminal and WebGPU graphics with a Canvas fallback.
- Windows requires the WebView2 Runtime. Linux requires WebKitGTK 4.1. Start with --classic for the previous GPUI workspace, including workspace replace and Task Inbox.

## [4.5.0] - 2026-12-26

- Start a note, open a folder, or switch between recent and pinned files from the redesigned welcome screen.
- See checklist progress in the sidebar, jump to completed tasks, and copy the remaining tasks as a Markdown checklist.
- Enter writing focus from Preview with Ctrl+Shift+Enter. Escape restores the previous layout, even after switching between reading and writing.
- Enjoy simpler tabs, more space between lines, and a centered 820 px column on fresh installs. Saved width preferences are preserved.

## [4.4.0] - 2026-12-20

- Add **Task Inbox** and **Find Backlinks** commands to scan the workspace off the UI thread (including open unsaved Markdown buffers) and jump directly to unchecked tasks or incoming local/wiki/reference links.
- Click the PDF page counter or press **G** to jump directly to a 1-based page number.
- Preview saved version snapshots side-by-side against the current buffer before restoring.
- Confirm before reloading modified files (including PDF annotations), make Reading mode reversible with **Escape** and a visible exit button, keep **Spaces** accessible in the compact header overflow menu, and show a helpful empty state in the outline sidebar.

## [4.3.0] - 2026-12-17

- Open or create Excalidraw drawings and watch a local agent edit them live through MCP or the command line.
- Choose **New Excalidraw** on the welcome screen or from the **+** tab menu, then **Copy MCP config** to connect an agent to that file. Use Excalidraw for manual drawing.
- Center unsaved changes prompts for tabs and the app window. The action buttons wrap on narrow windows.

## [4.2.0] - 2026-12-17

- Close any document with the × on its tab. A divider separates Explorer from the document in both themes.
- Use Ctrl+T to open a tab, Ctrl+F4 to close it, and Ctrl+Page Up or Ctrl+Page Down to switch tabs.
- Zoom out with Ctrl+Minus or Ctrl+Shift+Minus. Click the zoom percentage in the header or press Ctrl+0 to return to 100%.

## [4.1.0] - 2026-12-17

- PDFs fill the available width, offer a whole-page view and redraw at the display resolution when you zoom or resize.
- Create plain text and JSON files from the command palette. Jump to paragraphs and nested JSON keys from the sidebar.
- Validate, format or minify JSON from the header. Invalid input stays intact and the editor jumps to the error.
- Preserve UTF-8 and BOM-marked UTF-16 text and JSON files, including Windows line endings, when editing or replacing across files.
- Open text, log, JSON and PDF files with MDpeek from the Windows Open with menu.
- Updated GPUI Kit to 1.0 and refreshed the PDF, spreadsheet and Windows update libraries.

## [4.0.1] - 2026-12-13

- Markdown now fills the window by default. Switch widths from the view menu or keep a previously saved width.
- Pin frequently used files to the sidebar and switch between Edit, Split and Preview from the header.
- Insert Markdown blocks with the slash menu. The sidebar now lists unfinished tasks and jumps to their location in the document.
- Opening the terminal exits distraction-free mode, and closing the last document restores the workspace controls.
- Markdown has a single top bar. Formatting lives under Aa, and zoom and width controls share the view menu. The new Windows icon and both themes have been refreshed.
- Ordinary typing no longer triggers snippet suggestions. Reading and writing focus modes hide document controls. Start from a template or open a folder directly from the welcome screen.
- Reuse document statistics on redraw and avoid copying Markdown for previews when no wiki links need expansion.

## [3.8.0] - 2026-12-13

### Added

- Session restoration now remembers text cursor and editor scroll positions, Markdown preview scroll positions, and each Markdown document's Edit, Split, or Preview mode.
- The template picker includes ready-to-use Daily note, Meeting notes, and Project plan starter templates. A custom template with the same name replaces its starter template in the picker.

## [3.7.0] - 2026-12-13

### Added

- Signed update downloads on startup are enabled by default for installer-based Windows builds. Ready updates appear as a notification and title-bar button, with a clear install-and-restart dialog.
- Settings now shows the running version, and the command palette includes update check and install actions.
- Focus mode (`Ctrl+Shift+Enter`) hides the header, sidebar, terminal, and status bar while keeping the current edit, split, or preview layout; `Esc` leaves it.
- Markdown page width setting (Standard, Wide, or Full) applied to both the editor and the preview.
- Reusable document templates: save the active document as a template and start new documents from one. Templates fill `{{date}}`, `{{time}}`, `{{weekday}}`, `{{title}}`, and `{{date:FORMAT}}` / `{{time:FORMAT}}` placeholders.

## [3.6.0] - 2026-12-13

### Added

- Smart Markdown typing: automatic list, task, ordered-list, and blockquote continuation when pressing Enter, including clean exits from empty items.
- Optional typewriter scrolling keeps the line being written near the middle of the editor. Toggle it with Alt+Shift+T (Ctrl+Cmd+T on macOS) or in Settings.
- Local Markdown version history keeps up to 20 restorable snapshots as documents are saved. Restore a version from the command palette; restoration preserves the pre-restore state, is undoable, and does not write the file until saved.

## [3.5.3] - 2026-12-08

### Fixed

- Maximize Mdpeek reliably on startup.

## [3.5.2] - 2026-12-08

### Changed

- Open Markdown documents in Preview mode by default.
- Open fast workspace content search with Ctrl+F. Searching an opened file without a workspace folder searches that file's folder.

## [3.5.1] - 2026-12-08

### Fixed

- Render ordinary Markdown containing HTML comments or embedded HTML instead of failing as strict MDX. MDX parsing remains enabled for `.mdx` documents.
- Remove duplicate application branding from the compact workspace header.
- Start Mdpeek maximized.
- Track the foreground Unix terminal process when restoring terminal working directories, fixing macOS terminal directory detection.

## [3.5.0] - 2026-12-03

### Added

- Format JSON in the editor with one click. Formatting preserves key order, duplicate keys, and number spellings.
- Browse CSV/TSV files as tables and switch between worksheets in XLSX workbooks.
- Check for signed Windows updates in Settings, with an option to download updates automatically on startup and install them when ready.

### Changed

- Combined the workspace controls and document tabs into one compact header.
- Right-click a tab to close it or switch between Edit, Split, and Preview on Markdown documents.
- Ctrl+Plus and Ctrl+Minus zoom the active document, including the editor, spreadsheets, and PDFs. Ctrl+0 resets zoom.

## [3.4.1] - 2026-12-02

### Added

- Native PDF viewing with page navigation, zoom, freehand ink, highlights, and notes. Save an annotated copy while preserving the source PDF.
- Built-in terminal with tabs and splits, plus named Spaces that restore open documents, folders, and terminal layouts.

### Fixed

- Open the Windows app without showing a separate console window.
- Recognize Ctrl+Shift+Backtick in the Windows terminal shortcut.
- Protect against stale saves when the same file is open in multiple Spaces.

## [3.3.0] - 2026-12-02

### Changed

- Refreshed the light and dark workspace, including Quick Open, file tabs, the explorer, and the welcome screen.
- Improved the Edit, Split, and Preview controls and kept the active tab visible as the window narrows.

### Fixed

- Embedded the Mdpeek icon in the Windows executable so Windows can show it on the taskbar and file associations.

### Preview and navigation

- Set Markdown previews in a larger serif face with more line spacing. Increase the editor’s monospace text size and make the outline easier to scan.
- Make table headers easier to read in both themes and let wide preview tables scroll horizontally.
- Include underlined Markdown headings in the outline and scroll to headings without leaving Preview.
- Add a Copy file path button to the document status bar.
- Make welcome-screen recent files keyboard-accessible and shorten their folder labels within the workspace.

### Added
- Added freehand image annotation with color/size controls and non-destructive annotated PNG export.
- Added visual table row/column deletion, movement, and alignment cycling.
- Added editor line operations: go to line, duplicate, move up/down, and join with next.
- Added basic native Mermaid flowchart rendering in Markdown previews.
- Added a Markdown formatting toolbar and context-sensitive formatting shortcuts.
- Added command-palette text transformations for sorting, case conversion, table of contents insertion, and date insertion.
- Added copy-as-HTML/plain-text actions, browser preview, and bulk tab close commands.
- Added document back/forward history and keyboard zoom controls.
- Added persistent editor settings for line numbers, word wrap, autosave, and theme access.
- Added expanded document statistics with paragraph count and reading time.

### Known limitations
- Mermaid support currently covers basic flowchart/graph edges rather than the full Mermaid diagram language.
- KaTeX remains Unicode fallback rendering rather than full mathematical typesetting; PDF export remains a simple text pipeline rather than a system print preview.

## [3.2.0] - 2026-11-27

### Added

- Persistent recent files on the welcome screen and in Quick Open, with duplicate and missing paths omitted.
- Copy file path in the command palette and estimated reading time in the Markdown status bar.

### Changed

- Refreshed the light and dark workspace with Quick Open, explorer, theme, and command palette controls in the header.
- Improved active and modified tab indicators, file and outline navigation, and the welcome screen.
- Added direct Edit, Split, and Preview controls. Split stacks vertically in narrow windows, and the existing keyboard shortcuts still work.
- Replaced the app and installer artwork with a Markdown M and down arrow.

### Fixed

- Preserve the active file when restoring a session with missing files or untitled tabs.
- Keep save shortcuts from overwriting image files.

## [3.1.0] - 2026-11-27

### Added
- Added project-wide plain-text replacement across workspace files, with dirty-document protection and case-sensitivity control.
- Added a Markdown snippet picker and inline Markdown completion suggestions in the source editor.
- Added visual table editing at the cursor, including cell editing and row/column insertion.
- Added explicit zoom controls for Markdown previews and scrollable image zoom.

## [3.0.1] - 2026-11-27

### Fixed
- Restored the Windows migration path for existing v2 installations by publishing a signed NSIS installer and Tauri-compatible `latest.json` updater manifest with the native release.
- Pinned Linux release builds to Ubuntu 22.04 so the published binary runs on that LTS baseline instead of requiring the rolling `ubuntu-latest` glibc.

## [3.0.0] - 2026-11-27

The native GPUI rebuild. mdpeek is now a pure Rust desktop application rather than a Tauri/WebView app.

### Added
- Native GPUI application shell with multi-tab documents, split/edit/preview modes, file explorer, heading outline, quick open, command palette, workspace search, daily notes, session restoration, external-change reloads, and reading mode.
- Markdown rendering with GFM tables, clickable task checkboxes, alert surfaces, wiki/relative links, local images, math fallback rendering, table copying, and code-block copying.
- Markdown, text, code, CSV/TSV, and image document support.
- Link checker plus HTML, plain-text, and simple PDF export.
- Cross-platform Rust CI and release packaging for Windows, Linux, and macOS.

### Removed
- Tauri, Node.js, Vite, React, and the JavaScript application/runtime.

### Known gaps in the initial native release
- Mermaid diagrams, full KaTeX-typeset math, rich system print preview, visual table cell editing, project-wide replace, image annotation, installer signing, and automatic updates are not yet ported.

## [2.0.0] - 2026-11-21

The simplification release. mdpeek is a Markdown viewer/editor again — everything that made it an IDE, notebook, or knowledge base is gone. ~28,500 lines removed; the app is faster to boot, lighter to build, and calmer to use.

### Removed
- **Workspace hub** — Kanban board, calendar, tasks inbox, flashcard review, and note-graph views deleted.
- **Live collaboration** — P2P co-editing (Yjs + Trystero), share/join dialogs, wi-fi collab server, and the `mdpeek://` invite scheme.
- **Integrated terminal** — PTY backend (ConPTY), drawer UI, and related shortcuts.
- **Gamification** — writing-day streaks, word-count goals, quick-capture inbox, word-frequency tools.
- **Presentation mode**, **Pomodoro timer**, **capture HUD**.
- **Non-markdown viewers** — PDF viewer, Jupyter notebook viewer, audio/video player, Excalidraw and TLDraw canvases.
- **Knowledge tooling** — backlinks, tag pane, reference pane, snapshots + diff viewer, named workspaces, minimal mode.
- **6 themes** — theme count is now five: Light, Dark, OLED, Solarized Light, Nord.
- **Dependencies** — react, react-dom, @excalidraw/excalidraw, pdfjs-dist, yjs, y-protocols, trystero, tauri-plugin-deep-link, portable-pty.

### Changed
- `main.js` shrunk from ~10,300 to ~5,600 lines; `index.html` ~500 lines lighter; `base.css` 8,141 to ~5,100 lines.
- Doc model simplified: document types are now markdown, plain text, image, CSV, and code.
- README rewritten to describe the actual product.

### Fixed
- The Edit/Preview toggle (`#btn-mode`) lost its click listener during cleanup and silently did nothing — restored.
- Explorer toolbar buttons (open folder, close explorer) and the ⋯ menu's "Document outline" / "Search in folder" items were visible but unwired — restored.
- Autocomplete file cache now invalidates when the file tree refreshes.

## [1.9.0] - 2026-11-21

Lightweight footprint restoration, modern UI overhaul, package updates, and Tier 1 bloat removal.

### Removed
- **ConPTY Terminal Drawer**: Dropped `@xterm/*` and terminal drawer DOM to eliminate background process overhead and simplify window chrome.
- **TLDraw Canvas Redundancy**: Removed `tldraw` SDK (~440 transitive dependencies) to prune bundle size, standardizing on Excalidraw as the single infinite canvas engine.
- **Titlebar Pomodoro Pill & Streak Chip**: Removed `#pomo-status` HUD and status-bar writing streak flame chip to restore document reading space.

### Changed
- **Dependencies Updated**: Upgraded all core dependencies to latest compatible versions (`vite` 8.3.8, `vitest` 4.1.12, `@tauri-apps/api` 2.12.5, `@tauri-apps/cli` 2.12.6, all Tauri plugins, `marked` 18.2.1, `katex` 0.18.11, `lucide` 1.77.0, `dompurify` 3.4.18, `highlight.js` 11.12.0, `mermaid` 11.17.2, `yjs` 13.6.33).
- **Build Performance**: Shaved >1,100 transformed modules; production build time dropped from ~6.8s to 2.35s.

### Fixed
- **Calm Glass Design System Restored**: Reverted conflicting experimental paper color tokens in `tokens.css` and `workspace.css`. Restored high-contrast WCAG 4.5:1 compliant light and dark themes, frosted glass `backdrop-filter: blur(20px)` headers, traveling active tab indicator, elevated tab pills, and Linear-style Spotlight Command-K bar.

## [1.8.0] - 2026-11-08

The ⋯ overflow is no longer a bare dropdown — it's a filterable command menu.

### Added
- Type-to-filter search at the top of the ⋯ menu: live-filters the rows, shows a
  "No matching actions" empty state, `Esc` clears the filter (second `Esc` closes),
  and typing any character anywhere in the menu jumps into the filter.
- Every action row now carries an icon chip — a rounded tile that tints accent on
  hover and for active toggles — with the icons measured dead-center on both axes.

### Changed
- The menu is a wider, elevated panel (14px radius, layered shadow) with a footer
  pointing to the full command palette (`Ctrl+Shift+P`).
- Reopening the menu always resets the filter.

### Fixed
- Icon chips were invisible on dark themes (7%-ink fill fell below perception —
  only the active row's stronger tint read as a tile); now 11% ink with a legible
  icon color.
- Icons were top-pinned 5px high inside their tiles (`align-items` was missing;
  `place-items` is grid-only and did nothing) — measured 0px offset on all rows.
- The zoom pill's outer border stacked against surrounding rules read as a doubled
  line; it's now a borderless fill-only pill.
- Go back / Go forward rows removed from the menu — navigation stays on
  `Alt+←/→` and the palette's Back / Forward commands.
- `package-lock.json` now bumps with releases (it was left at 1.6.1 by the 1.7.0
  release, failing a repo-hygiene test on main).

## [1.7.0] - 2026-11-08

A UI-trust round: every screen from a full visual audit was rebuilt or fixed, and every
button hover and page was re-verified pixel-by-pixel in both light and dark themes.

### Changed
- Settings now has a single entry point: the standalone topbar gear is gone and Settings
  is pinned at the bottom of the ⋯ menu (resolves the "two settings buttons" confusion).
- Share dialog redesigned: header ✕ close, the local Wi-Fi URL on its own full-width row
  (no more `http://19…` truncation), and End session is a quiet danger outline instead of
  a filled coral button. "Hide panel" removed.
- Remote P2P tab filled out with a three-step guide and a styled security warning.
- More menu compacted (no longer near viewport height) with shortcut hints on every item
  that has one, consistent ellipses on dialog-opening actions, an elevated panel that no
  longer blends into the document, and differentiated Copy-as-HTML / plain-text icons.
- Settings header actions are labeled (Export / Import / Reset), the Features category
  uses a sparkles icon instead of a dollar sign, General dropdowns share one width, and
  the active sidebar category is accent-tinted.
- Editor status bar shows a clean "Saved" / amber-dotted "Edited" chip instead of the
  old "· saved" that read like a stray dirty-flag glyph.

### Added
- Command palette selection now follows the mouse (hover moves the highlight, so the
  row under the cursor is always the row Enter runs).
- In-app companion preview is honest: it probes the companion server first, shows a
  loading spinner, a retryable error screen when unreachable, and a "Waiting for
  device…" badge until a peer actually connects (the old version was a black iframe
  with a false "Live Sync" badge).
- Edit/view pane divider gained a resting grip and a full-accent hover; fold carets in
  the gutter appear on editor hover (VS Code style) instead of looking like stray dots.

### Fixed
- Toggle rows in the ⋯ menu (Document outline, Reading mode) carried an `.active` class
  with no visible style — they now show an accent-tinted state.
- Empty "Tools" group label rendered with zero items when features were off.
- Disabled menu rows (Go back / Go forward) were ~2:1 contrast mud; now legible yet
  clearly inert.
- Unchecked task-list checkboxes were nearly invisible on dark themes.
- Settings toggle hover delta was imperceptible; off-state track lacked contrast.
- Empty menu groups (label + separator) now hide automatically.

## [1.6.1] - 2026-11-06

### Fixed
- Replaced external browser tab launch with an integrated in-app iPad companion preview modal directly inside mdpeek.
- Eliminated external browser triggers during Wi-Fi collaboration workflows to keep collaboration testing entirely in-app.

## [1.6.0] - 2026-11-06

### Added
- Local Wi-Fi collaboration for iPads, tablets, and mobile devices connected to the same local network.
- Embedded zero-dependency HTTP and Server-Sent Events (SSE) server in Rust providing real-time bi-directional synchronization with sub-second latency.
- Built-in scannable QR code generator and local network URL in the Share dialog with tabbed interface ("iPad & Local Wi-Fi" vs "Remote P2P Link").
- Standalone touch- and Apple Pencil-optimized companion web app served directly to iPads over local Wi-Fi:
  - Live split, edit, and preview Markdown views with quick touch formatting toolbar (headings, bold, italic, strikethrough, inline code, lists, task checkboxes, blockquotes).
  - Interactive task checkboxes synced live to desktop.
  - Excalidraw-compatible freehand drawing canvas with Apple Pencil support, pen/eraser/shapes/colors, undo/clear, and real-time canvas synchronization.
  - Dark and light theme matching desktop mode.
- Desktop presence indicators and status pill updates showing connected iPad collaboration sessions.

## [1.5.1] - 2026-10-23

### Fixed
- Keep the settings header actions and close button aligned to the right edge of the dialog at desktop widths.

## [1.5.0] - 2026-10-23

### Changed
- Redesigned the workspace with warm paper surfaces, ink typography, ruled lists, and restrained orange selections in the default light and dark themes.
- Reorganized the home screen around document actions and a recent-document index while preserving existing shortcuts and functionality.
- Unified tabs, reading and editing panes, settings, menus, and workspace boards with consistent spacing and controls.
- Improved narrow-window layouts, including separate toolbar and tab rows when document controls are visible.

### Fixed
- Improved keyboard focus, document-link, syntax-highlight, and settings-field contrast.
- Aligned reading content to a consistent measure and removed decorative window chrome from theme previews.

## [1.4.4] - 2026-10-13

### Fixed
- Keep keyboard focus inside dialogs, restore it when they close, and suppress workspace shortcuts while a dialog is open.
- Release dialog focus before applying table or version-comparison edits to the document.
- Add accessible names to editor, search, collaboration, settings, and table controls; announce command-palette selection and support keyboard theme selection.
- Restore matching settings-search cards, reset searches when reopening settings, and prevent release-note headings from duplicating workspace IDs.
- Keep settings navigation, theme choices, shortcuts, release notes, and command-palette controls reachable in narrow or short windows.
- Improve small-text and filled-button contrast across the theme palette.

## [1.4.3] - 2026-10-11

### Changed
- Replaced the two-row desktop header with a compact title bar, clear document actions, and more space for tabs.
- Moved reading, navigation, explorer, folder search, and zoom controls into the keyboard-accessible More menu.
- Added a new split-folio logo across the app header, welcome screen, favicon, installer, and native app icons.
- Kept narrow layouts usable by placing tabs below the controls at phone widths.

## [1.4.2] - 2026-10-10

### Changed
- Refreshed the home screen and workspace with a clearer toolbar, better spacing, responsive layouts, and keyboard navigation.
- Added the `VITE_TLDRAW_LICENSE_KEY` build setting. Production TLDraw remains pending until a valid license key is supplied.

### Fixed
- Saving and restoring sessions preserve unsaved edits, including drawing changes and edits made while a save is in progress.
- Task checkboxes update the correct source line across nested lists and quoted tasks; conflicting keyboard shortcuts no longer run twice.
- File watching targets the correct document and preserves unsaved work when files change externally.
- The terminal reports shell exit correctly and cleans up sessions that finish connecting after a timeout.
- Drawing exports report failures, corrupt drawing files remain protected, and shared drawings load and retain simultaneous edits to separate shapes.
- Collaboration preserves plain-text mode and cancelling a join prevents a late connection from opening another tab.
- Hard-wrapped markdown (documents authored at a fixed wrap column, e.g. agent-generated or `fmt`-style prose) now reflows into flowing paragraphs in the preview instead of rendering a staircase of chopped lines at every source newline. Hand-typed short lines keep the single-Enter line break, and explicit two-trailing-space breaks are always honoured.

## [1.4.1] - 2026-10-05

### Fixed
- Save and Save As are hidden for read-only PDF, image, CSV, notebook, and media tabs, preventing empty viewer content from replacing source files.
- The welcome screen switches to a compact layout at the default window height so its recents, shortcuts, and feature hint stay in view.
- Save As, media seeking, graph node selection, and command-palette result highlighting now handle their interactive states correctly.

## [1.4.0] - 2026-09-28

A dramatic UI overhaul across all major surfaces — welcome screen, command palette, settings dialog, editor experience, and overall visual polish — bringing a more sophisticated, premium feel to the app.

### Changed
- Welcome screen: larger logo (76px), bolder title (42px/800w), more generous spacing, refined card design with stronger shadows and smoother hover sheen
- Command palette: wider card (600px), larger border radius (20px), stronger layered shadows with accent glow, bolder active items
- Settings: taller category items (42px), slide-on-hover effect, glowing active indicator with accent halo
- Editor: taller pane headers (36px), refined toolbar buttons with spring transitions, improved status bar
- Visual polish: increased markdown body padding, bolder headings with thicker borders, refined code blocks with larger radius and stronger shadows, improved tables with overflow hidden and shadows, better blockquotes with thicker borders

## [1.3.0] - 2026-09-27

A premium UI overhaul across all major surfaces — welcome screen, command
palette, settings dialog, editor experience, and overall visual polish —
bringing a more sophisticated, Linear/Things 3-level feel to the app.

### Changed
- Welcome screen: gradient brand title, sheen-sweep hover animation on action
  cards, backdrop blur depth layers, more generous spacing throughout
- Command palette: wider card (560px) with accent ring glow and backdrop blur,
  increased item padding, font-weight on active items
- Settings dialog: frosted-glass backdrop blur on the sidebar, more padding
- Editor: taller status bar with backdrop blur, wider letter-spacing on pane
  headers, token-based transitions on toolbar buttons, smoother hover surfaces
- Visual polish: markdown body font-smoothing and text-rendering optimizations,
  tighter heading letter-spacing, refined blockquote padding, find bar backdrop
  blur, smoother modal exit animations, app header theme-transition support

## [1.2.0] - 2026-09-20

A UX-quality round driven by six parallel design audits (onboarding, editor,
workspace, visual system, modals/settings, viewers), implementing the
highest-impact recommendations, then re-verified by two independent QA
subagents.

### Added
- "See a sample document" action on the welcome screen's empty recents panel
  (`src/lib/sample-doc.js`) — a first-run user sees mdpeek render before they
  have any file at hand.
- First-run transparency: when Minimal mode is on, the welcome screen says so
  with an "Explore all features" shortcut that deep-links to Settings →
  Features (`openSettings()` now accepts a category).
- Undo for Kanban card deletion: a toast with an inline "Undo" action
  replaces the silent one-click destroy; the toast system gained an action
  button.
- Destructive palette commands ("Close other tabs", "Close all tabs", "Quit
  mdpeek") render with a danger label.
- Arrow keys switch workspace tabs; "Again" on a new flashcard advertises
  "Today" instead of a misleading "1d".

### Changed
- The welcome "New Note" card now lands directly in the editor (its own
  promise); Ctrl+N and the tab-strip "+" still honor the new-tab-format
  setting.
- Command palette default (empty-query) list keeps the curated command order
  instead of floating short labels to the top; multi-word query highlighting
  renders as contiguous word runs inside a proper inline label span.
- The welcome footer leads with Ctrl+Shift+P (the palette), the app's
  flagship shortcut.
- Reading measure: on wide viewports (≥960px) rendered prose is capped to
  ~736px and centered instead of running 125+ characters per line.
- Code comments on accent-colored buttons: new `--on-accent`/`--on-danger`
  tokens per theme — pastel-accent themes (nord, dracula, catppuccin,
  tokyo-night, oled) now render dark ink on accent/danger fills, fixing
  white-on-pastel contrast as low as 2.0:1.
- Untitled notes derive their tab/window/quick-switcher title from the first
  heading or line while writing (they used to say "Untitled" forever).
- Kanban board columns fill the pane height with per-column scrolling; the
  toolbar's dead "Filter…" box hides on Calendar/Review/Graph; tasks rows
  scope the pointer affordance to the rows that actually open notes.
- Export toasts report the real saved filename; export failures show plain
  copy with the detail in the console; more success toasts classify as
  success.
- Nord's code blocks get a tonally lifted background (was identical to the
  page background); kanban stats and calendar chips use tabular numerals;
  context-menu/palette/kanban-input paddings normalized to one rhythm.

### Fixed
- Find bar: pressing Enter while navigating matches could insert a newline
  over the highlighted match (focus jumped into the editor mid-keypress);
  focus now stays in the find bar, and match navigation no longer steals
  focus or snaps scroll during live search.
- Find bar: "Replace" and "Replace all" wiped the native undo stack (Ctrl+Z
  did nothing) and replace-all threw the caret to the document top — replaces
  are now native-undoable single edits with the caret anchored at the first
  replacement.
- Find bar: scroll-to-match now uses the wrap-aware editor mirror instead of
  line-number math that ignored soft wrapping.
- Audio files crashed the media viewer mid-render ("Cannot read properties
  of null") and read as an unsupported format; the fullscreen control is now
  guarded for audio's control bar.
- In-document anchors (footnotes, `[x](#heading)`) no longer open a new
  window — they scroll in place with a brief target flash.
- "Compare version…" from view mode flips the doc to edit mode for the diff
  and now restores the original mode when the diff closes without applying.
- An empty CSV shows a calm "This file is empty" state instead of a red
  "Couldn't open" error; notebook array sources without trailing newlines no
  longer collapse cell lines together; CSV cells carry their full value as a
  tooltip.
- Entering edit mode focuses the textarea when nothing else holds focus (the
  first keystroke used to go nowhere after session restore).
- Prose-highlight and word-frequency toggles now apply live in the
  edit-mode preview; clicking a word in the word-frequency popover seeds the
  find bar.

## [1.1.2] - 2026-09-19

Fourteen fixes from a four-agent UI/UX audit that probed the editor, workspace
widgets, modals/settings/palette, and every viewer across all eleven themes in
a real browser.

### Fixed
- **Editor crash on every keystroke**: `updateEditorStatus` referenced a
  block-scoped writing-goal variable outside its block, throwing on every
  status update. The first typed character kicked the user to the welcome
  screen (swallowing the keystroke), restoring an edit-mode session wiped all
  tabs at boot, and autocomplete plus autosave never ran while typing.
- Writing-day streak was inert — all call sites wrote to a no-op store, so
  the 🔥 chip never appeared. Now persists to localStorage.
- A restored PDF tab that fails to load showed a completely blank viewer: a
  stale PDF controller's teardown wiped the shared document container (this
  also hit when switching tabs while a PDF was still loading). Destroy is now
  ownership-scoped and can only clear its own mount.
- Tasks inbox "Done" filter listed open Kanban cards; summary counts were
  wrong with the filter active.
- Flashcard review summary: "Session complete." was overwritten with
  "0 cards due" after the last card, and the richer "All caught up — N cards
  tracked." line was overwritten the moment Review opened.
- "Compare version…" silently did nothing from view mode (the default open
  mode); it now switches the doc to edit mode before diffing.
- Esc didn't close Settings, the close/quit dialog, or the share panel when
  focus was outside them; those dialogs now take focus on open and a global
  Esc peels open modal layers before touching the workspace hub.
- Kanban inline edit's Esc closed the entire workspace hub, and the graph's
  pinned focus ("Esc to exit") was unreachable with the pin surviving hub
  close/reopen. Both are now handled in the capture-phase keymap and the pin
  clears on close.
- Command palette: Esc was dead when focus moved to the results list; the 12
  picker overlays shared one duplicate DOM id (`quick-switcher`); every picker
  was labelled "Picker" — ids are now unique and each picker names itself.
- "Match system" theme mode ignored OS theme changes when switched
  mid-session (the live listener was only installed at boot).
- Code comments were nearly invisible in four themes — contrast 1.69 (nord),
  2.51 (dracula), 2.51 (catppuccin, reusing the dracula sheet) and 2.93
  (Solarized Light) vs the 3:1 floor; muted overrides keep the hierarchy
  while passing.
- Viewer error panels (image/media/notebook/CSV) no longer dump raw JS error
  text like `convertFileSrc is not a function`; internals go to the console
  and the panel shows a plain sentence.
- The 240px TOC rail no longer squeezes the document below 700px window
  width, where it consumed 37%+ of a minimum-size window.

## [1.1.1] - 2026-09-17

### Fixed
- Saving an untitled plain-text note now opens the Save As dialog with the
  "Plain text" filter and a `untitled.txt` default name. Previously the
  dialog offered Markdown only, so a `.txt` note could be saved with a `.md`
  extension and reopen as Markdown.

## [1.1.0] - 2026-08-23

A thirty-pass UI polish loop across every surface — foundations, chrome,
editor, viewers, widgets, and modals — with a build + full test-suite
verification after each pass.

### Added
- No-flash theme boot guard: the saved theme (manual / system / time-of-day)
  resolves before first paint, plus `color-scheme` meta so native widgets and
  scrollbars match from frame one.
- Focus-widget presentation layer: Pomodoro progress ring with phase-tone
  crossfade, writing-goal milestone flashes, streak flame intensity tiers
  with bronze/silver/gold badges.
- Flashcard review: 3D card flip, semantic rate buttons with keyboard hints,
  cloze-deletion highlighting, session progress bar, confetti-lite finish.
- Presentation mode: direction-aware slide transitions, auto-fading chrome,
  deck↔reading crossfade, draggable speaker-notes panel.
- Canvas viewers (Excalidraw/TLDraw): framed canvas well, loading shimmer,
  edit/read-only mode chips, saved pill, friendly corrupt-file state.
- Media viewer: custom control bar, scrub/volume thumb growth, PiP support;
  notebook viewer: cell-type badges, inset outputs, collapse chevrons.
- PDF viewer: stable-width page input, real prev/next disabled states,
  page-jump ring, styled auth/error cards.
- Graph view: node hover halos, edge-flow emphasis, tooltip cards; stats:
  count-up numbers, staggered bars, frequency chips.
- Terminal drawer: per-tab status dot (starting/running/exited), crash banner
  with restart affordance, glowing resize handle.

### Changed
- Tables render as framed cards with hairline rows and eased hover; images
  get an inner hairline ring so light screenshots read as framed figures.
- Welcome screen choreography retimed on motion tokens; action cards lift
  with shadow trails and accent icon washes.
- Tab strip: scroll-edge fades, three-step hover depth, breathing dirty dot,
  drag ghost + insertion bar, smooth into-view scrolling.
- Command palette: dedicated open animation, gliding selection crossfade,
  match-highlight pills, keycap footer; autocomplete dropdown fixed (its
  list element was never wired) with hover↔keyboard parity.
- File explorer: hover ramp, drop-target ring, indentation guides, TOC
  marker pill; sidebar icons normalized across themes via color-mix.
- Modals: spring settle, blurred scrim, internal scroll shadows; menus get
  two-step hover ramps and focus-ring upgrades.

### Fixed
- Invalid WAAPI easing (`var()` in `easing:`) silently disabled tab pop/settle
  animations — now literal token mirrors.
- Reader selection was dark-on-dark when app theme and reader theme disagreed;
  reader TOC is now a true left rail instead of squeezing above the article.
- Solarized Light muted text below 3:1 contrast; GitHub theme swatch no longer
  disagrees with its background.
- Reduced-motion coverage extended to press/hover micro-interactions, welcome
  halo, dropzone ants, and all injected style blocks.

## [1.0.0] - 2026-08-22

Fifty-six bug fixes from a systematic twenty-pass audit across every module.
Headliners: two whiteboard export paths that never worked, an XSS in the
editor's wrap mirror, several race conditions in the PDF renderer and P2P
collab, and a long tail of silent math and state bugs.

### Added - workspace
- Polished the kanban board, calendar and interactive graph views.
- Polished the Settings panel's top section (#1).

### Fixed - rendering & markdown
- Fences in dynamically registered highlight.js languages never highlighted:
  the render LRU kept serving the plaintext-fallback HTML for identical input
  after registration. The cache now clears when a language registers.
- Front matter preceded by a UTF-8 BOM leaked into the preview as raw text -
  the `---` opener match didn't allow the BOM that file reads preserve.
- Quoted YAML values lost interior quotes: the quote-strip regex matched
  across interior quotes, turning `tags: ["a", "b"]` into `a", "b`.
- TOC counted headings inside `~~~` fences and emitted duplicate slugs that
  jumped to the wrong heading; fence tracking and slug deduping now mirror
  the renderer.
- Table cells split on `\|` after any single backslash, corrupting rows with
  Windows-style paths, and a content-ending `\|` was eaten; pipe escaping now
  checks backslash-run parity (shared by the editor's table tools).
- Copy-as-Markdown from the CSV viewer broke GFM tables when quoted cells
  contained newlines; embedded line breaks are flattened to spaces.
- HTML comments leaked into copy-as-plaintext and word counts.
- Stripping angle-bracket markup deleted prose between comparison operators
  (`5 < 6 and 7 > 3` lost "6 and 7").
- Subscript matched leading-space bodies (`~ b~`) and superscript mangled
  `^..^` sequences inside link URLs.
- Abbreviations could nest one key's `<abbr>` inside another key's title
  attribute; replacement is now a single longest-first pass.
- Smart paste: nested HTML lists arrived flush-left and renumbered wrongly;
  `<pre>` blocks had indentation and newlines collapsed.
- Diffing against CRLF snapshots marked every line changed.
- `:mouse:` collided with the computer-mouse emoji shortcode, making the
  mouse face unreachable.

### Fixed - editor
- Cross-site scripting via the wrap-measurement mirror, which injected raw
  line text as HTML instead of escaping it.
- Ctrl+K link insertion read a stale document snapshot and could clobber
  characters typed while the clipboard fallback ran.
- Moving lines up/down in a document starting with a blank line appended a
  stray newline; the position clamp misfired at offset zero.
- Formatting a table whose caret sat on prose between two tables swallowed
  the prose into the block and deleted it on save.
- Formatting a table clipped one character off each side of the selection.
- The fold gutter's click listener was never removed on destroy.

### Fixed - viewers
- Excalidraw and tldraw PNG/SVG exports always failed: calls used outdated
  positional arguments / a Set where an array of shape ids is required.
- PDF zoom could be silently skipped when a stale page render resumed
  mid-flight, and cancelled renders deleted newer tasks' map entries,
  allowing concurrent draws onto one canvas.
- Image annotation exports drew strokes thicker than shown on screen
  (device-pixel-ratio applied twice at different stages).
- The diff viewer's "Use this version" button never hid: author CSS outranked
  the UA `[hidden]` rule; it now toggles a real class.
- Respawning the terminal with two rapid Enters spawned two PTYs and
  orphaned one shell process.
- Link checker falsely flagged angle-wrapped targets like `[a](<Foo.md>)` as
  broken.

### Fixed - workspace & search
- Saved folder-expansion state bled across sibling roots sharing a path
  prefix (`C:\work` vs `C:\work2`); boundary checks require a separator.
- Collapsing a folder while its listing was still in flight left orphaned
  child rows behind.
- Folder search crashed on the first click after being closed, and switching
  folders mid-search kept stale results as Replace-All targets.
- Replace-All's shortcut ignored Shift/CapsLock (only lowercase `a` matched).
- A dismissed autocomplete dropdown resurrected when its in-flight fetch
  resolved, and re-initialising stacked duplicate window listeners.
- Confirming an IME composition with Enter submitted the capture HUD mid-
  typing.
- Clipboard and external-link context-menu icons rendered empty (never
  registered); Dockerfile/Makefile icon special-cases missed Windows-style
  paths.

### Fixed - timers, stats & data
- Writing streaks never counted multi-day runs in timezones west of UTC:
  date stamps parsed as UTC midnight landed on the previous local day.
- Corrupt Pomodoro settings produced NaN countdowns instead of falling back
  to defaults.
- Spaced repetition scheduled "hard" reviews identically to "good" (dead
  ease clamp).
- The writing-goal chip displayed "100%" just before completion (rounding
  disagreed with the done flag).
- Snapshots younger than a minute reported "0 min ago".
- Stale or scalar localStorage payloads crashed recents/session restore;
  quota errors from session/template saves threw into UI handlers.
- A stale exit animation timer force-hid elements re-shown within the same
  window.

### Fixed - collaboration
- Local drawing edits echoed through Yjs awareness into an endless
  updateScene loop; self-originated transactions are now skipped.
- Joining a session that ended during the join window left a dangling
  listener and threw from a bare timer.
- Cancelling a pen stroke (pointercancel) left it armed so later moves kept
  extending it.

## [0.69.0] - 2026-08-17

Editor text-editing fixes for the long-standing "line numbers don't sit on
their lines" bug. The gutter measures wrapped-row heights through a hidden
mirror of the textarea; three defects in that pipeline accumulated drift and
one silently disabled a setting.

### Fixed - editor
- Line numbers no longer drift off their text lines after zooming:
  syncGutter pinned an absolute inline line-height (px) on the textarea and
  gutter, and that pin permanently outranked the CSS ratio (1.6). After any
  zoom or font-size change the pin kept the old pixel height while the
  glyphs grew — text overlapped and the numbers slid off their lines, a
  little worse on every wrapped row. The pin is now re-derived from the live
  font size × ratio on every sync, so the ratio survives zoom.
- The "Word wrap" setting actually turns wrapping off now. The stylesheet
  pins `white-space: pre-wrap` on the textarea, and author CSS overrides the
  `wrap="off"` attribute — long lines kept wrapping no matter what the
  setting said. Wrap-off now sets inline `white-space: pre` so lines really
  stay single-row with horizontal scrolling; soft wrap restores the CSS
  default.
- The measurement mirror copies the textarea's computed wrapping regime
  (`white-space`, `overflow-wrap`, `word-break`, `letter-spacing`), so gutter
  row heights stay honest with wrapping off.
- Toggling word wrap in Settings re-syncs the gutter immediately instead of
  waiting for the next keystroke (numbers used to start drifting the moment
  the setting changed).
- The mirror is built only after the final integer-pixel line-height is
  pinned, fixing a first-render ordering bug where rows were measured
  against a stale height.

### Changed - editor
- The "Line spacing" setting now applies to the editor as well as the
  preview — the editor line-height was hardcoded to 1.6 while the preview
  honored the setting, so spacing is now consistent across edit/view modes.

## [0.68.0] - 2026-08-17

Drawing overhaul: a dedicated audit of the Excalidraw + TLDraw integrations
turned into data-loss fixes, PNG/SVG export, a canvas status bar, and four
crash/layout regressions caught by headless-browser verification.

### Fixed - data loss
- Excalidraw saves now serialize with the `local` flavor. The default
  ('database') branch silently stripped embedded image files AND cleared
  zoom/scroll appState on every save — pasted images vanished from saved
  scenes. 'local' keeps both, so scenes round-trip losslessly.
- Switching tabs or closing within the 1s save-debounce window no longer
  drops the last strokes: both canvases flush the pending save through
  onSave on destroy. The same flush now runs on app quit and on the
  auto-save timer, and closing a canvas tab serializes the live scene before
  the dirty check.
- Unsaved canvas tabs never auto-saved at all — edits reached disk only via
  explicit Ctrl+S. Canvas saves now schedule the auto-save timer exactly
  like text edits.
- TLDraw theme switching no longer reverts drawings: the `colorScheme` prop
  sits in tldraw 5.x's editor-construction dependency array, so every theme
  change disposed and recreated the Editor, re-loaded the open-time snapshot
  over the user's edits, and the autosaver persisted that reversion. Theme
  is now applied imperatively via `editor.user.updateUserPreferences`.
- TLDraw no longer flips freshly opened .tldr files to "edited" ~1s after
  open with zero changes (the initial snapshot load is a user-source store
  put; it's now suppressed from the autosaver).

### Fixed - crashes / layout
- Tab switch into a canvas tab aborted the whole re-render:
  autocomplete's hide() dereferenced `.textarea` on a null editor (canvas /
  pdf / home tabs have no editor), so opening TLDraw while any Excalidraw
  tab existed silently failed to mount.
- Every document mousedown threw `ReferenceError: isOpen is not defined`
  from folder-search's click-outside handler (shipped in 0.67.0) — it was
  referenced but never defined.
- Restored canvas tabs mounted 0px tall (invisible) after app restart: the
  boot-time double render hit the new same-doc guard after the branch's
  class cleanup had stripped the host class. Canvas branches now declare
  their host class themselves, and both viewers use per-container ownership
  tokens so a stale lazy-load can never strip a newer mount's classes/DOM.
- Re-rendering the same canvas doc (settings toggle, dirty-flag transition)
  re-ran the full mount and leaked the first React root; a guard now keeps
  the live instance.
- Excalidraw's dead `.markdown-body.excalidraw-host` CSS selector was
  replaced with the `#document` host rules the app actually applies; the
  corrupt-file warning banner is a styled sibling instead of raw text.
- The file watcher no longer clobbers unsaved canvas edits with an empty
  read-back (it reports content only, not the renamed path).

### Added
- Export any drawing to PNG (2x) or SVG (vector) via the toolbar Export
  button or the command palette ("Export drawing as PNG/SVG"); the Rust
  save dialog filters by the chosen format.
- Canvas status bar: live element/shape count + which engine is mounted,
  replacing the words/chars counter that canvas tabs used to blank.
- Command palette entries "New Excalidraw drawing" and "New TLDraw drawing"
  create untitled canvases directly.
- Closed-tab restore (Ctrl+Shift+T) and version-history snapshots carry the
  canvas flags, so drawings reopen as drawings and restore as drawings;
  version compare explains it is text-only instead of diffing JSON.
- Corrupt .excalidraw JSON shows a dismissible warning banner ("saving will
  replace the original file") instead of silently starting blank.
- Save button is available on unsaved canvas tabs; live-share and the
  reference picker are explicitly guarded for TLDraw tabs.

### Changed
- tldraw bumped to ^5.3.1 (drop-in; no API changes needed).

## [0.67.0] - 2026-08-14

Feature loop: four parallel audits (editing surface, navigation/reference,
document viewers, workspace hub) turned into fixes + capabilities across the
whole app.

### Fixed - behavior bugs
- Accepting an autocomplete suggestion with Tab/Enter no longer double-fires
  the editor's own key handler (it inserted a stray indent/newline).
- Folder-search "jump to in-document match" threw a TypeError every time —
  the find bar's `open(query, { focus })` API was missing entirely.
- Find bar on canvas tabs (Excalidraw/TLDraw): an undeclared variable threw
  on Ctrl+H and F3, freezing the bar.
- Notebook viewer: an inverted guard meant async-loaded language grammars
  (rare kernels) never re-rendered their code cells.
- TOC built heading text into innerHTML unescaped — markup DOMPurify had
  removed from the document body could re-execute from the TOC.
- PDF prev/next buttons jumped back to page ~2 after manual scrolling (they
  read a stale page input); the input now tracks the visible page, and page
  jumps clear the sticky toolbar.
- Esc dismissing a picker no longer cascades through to close the reference
  or tag pane behind it.
- Folder-search: the replace field re-grepped the whole folder per keystroke
  (now debounced); "click outside to dismiss" was dead code; Alt+Enter
  "replace focused file" always replaced the FIRST result file — it now
  targets the hovered/keyboard-selected file.
- CSV viewer announced "ascending" on every column of a sorted table.
- Editor gutter line numbers jumped to the top after any line-count change.
- Smart-key edits (auto-pair, Tab indent, list continuation, Ctrl+B) wiped
  the native undo stack — edits now land via an undoable path so Ctrl+Z
  works.
- Review: flashcards written in heading syntax ("## What is X?") were never
  discovered; card scheduling state was keyed by line number, so inserting a
  line above a card reset its whole SRS history (now content-keyed).
- Review hints lied about intervals ("Again" showed "<1m"; it schedules
  +1 day) — hints now show the real next interval, and the session-complete
  date is locale-formatted.
- Pomodoro drifted when minimized to tray (WebView2 throttles background
  timers) — ticks now use wall-clock elapsed time.
- Tasks inbox counted sample checkboxes inside fenced code blocks and
  toggling them rewrote code samples.
- Moving a Kanban card destroyed its creation timestamp (old cards read
  "just now" and reshuffled); moves are recorded separately now.
- Quick capture left the calendar's word-count memo stale.
- Shared+dirty tabs rendered two identically-green dots; the dots are now
  distinguished (dirty = accent, shared = green).
- A nested HTML comment tripped the build's HTML parser.

### Added
- Editor: typing a bracket or quote over a selection wraps it (the classic
  "["-to-link workflow); Enter on a task-list item carries `[ ] ` forward;
  IME composition is no longer hijacked.
- Review sessions are keyboard-operable: Space/Enter reveals, 1-4 rate;
  "Again" re-queues the card later in the session (once).
- Pomodoro: phase label + skip/reset buttons on the pill, and configurable
  focus/break/long-break/every-N durations in Settings → Features.
- Tasks inbox: Open/Done/All filter (completed cards were previously
  invisible); the dead "By due date" sort option was removed.
- Kanban cards are keyboard-operable: arrows move between columns, Enter
  edits, Delete removes.
- Tab strip: role=tab semantics, roving tabindex with arrow-key focus,
  Enter/Space activation, a focusable close button, and drag-to-reorder.
- File tree: full keyboard navigation (arrows/Enter/Space), treeitem roles,
  and expansion state persists per folder across restarts.
- CSV viewer: "Copy as Markdown" copies the visible (filtered/sorted) rows
  as a GFM table.
- Diff viewer: "Ignore whitespace" toggle + focus moved into the dialog and
  restored on close.
- Image viewer: keyboard-toggle fit/actual size; the meta pill shows
  dimensions and the current zoom mode.
- Graph: "Hide unlinked" toggle; re-layouts on window resize.
- Calendar: click the month label for a month/year jump picker.
- Folder-search results are keyboard-navigable (arrows + Enter) with a
  visible selection; match counts are announced to screen readers.
- Back-to-top floating button for long documents.
- Autocomplete: dropdown flips above the caret near the viewport bottom,
  hides on outside clicks, refuses stale accepts after caret moves, and
  exposes combobox semantics (aria-expanded/aria-selected).

### Changed
- Tag/reference panes align under the header token (were 4px off), start at
  the top in focus mode, and slide in like the find bar.
- `--radius-md` token defined (was silently undefined in three viewers);
  PDF viewer container rule fixed (was dead) and notebook error output uses
  theme danger tokens.
- Duration/easing token sweep across tree, tabs, tag chips, CSV/PDF/image/
  media viewers; PDF toolbar shadow tokenized.
- Removed dead code: orphaned code-copy module (+ its CSS block + tests),
  unused PDF-viewer imports, unreachable folder-search preview helper.

## [0.66.0] - 2026-08-14

Feature-UI sweep across the workspace hub and overlays: every remaining
panel now uses the design tokens (spacing, durations, easing, focus rings,
theme-aware color-mix), plus a batch of long-standing behavior bugs.

### Fixed - behavior bugs
- Quick switcher: a dead recent-file entry showed "Could not open: undefined"
  — the toast now names the file (the item exposes `label`, not `name`).
- Meeting Notes snippet: the template's date was computed once at app start,
  so it inserted a stale date; it is now evaluated when the picker opens.
- Calendar: saving a daily note never dropped the month memo, so the
  activity dot / word-count chip never appeared until a manual re-scan.
- Presentation style toggle: the button label showed the style you would
  switch TO ("Reading" while in deck mode); it now shows the current style.
- Table editor: the sticky column header row let cell content bleed through
  when scrolling — it now paints an opaque elevated background.

### Added
- Presentations have a visible Exit button (top-left) — Esc was previously
  the only way out.
- Quick capture HUD: the textarea grows with input (up to ~6 lines), and a
  failed save tints the error line red via `.capture-error`.
- TOC rail shows "No headings yet" instead of a blank column for documents
  without h1-h3.
- Graph node labels truncate at 18 chars with the full name in a native
  tooltip.
- Word-frequency items are keyboard-operable (Tab focus + Enter/Space).
- Quick switcher empty state says "No recent files yet" when nothing is
  open yet; typed queries still say "No matches".
- Collab pill is focusable and opens the share panel with Enter/Space.

### Changed - UI polish (token/contrast pass)
- Inputs and textareas inherit the app font everywhere (including pickers).
- Toasts: tokenized enter/leave animations, click-to-dismiss cursor.
- Context menus use the elevated shadow token.
- Command palette: card focus ring, accent-colored active row, focusable
  hints.
- Kanban: softer card shadows, accent drop ring while dragging, checkbox
  glyphs re-tinted against accent, delete button revealed on card focus.
- Pomodoro pill: full hover/active/running states, break time tinted green,
  pulsing status dots.
- Calendar cells: focus rings, calmer out-of-month dimming, today pill,
  ellipsized word counts.
- Slideshow arrows: theme-aware glass surfaces, accent hover, focus rings.
- Reader TOC: active item gets the accent-soft tint + weight, tokenized
  transitions.
- Peer carets animate with the spring easing; name labels contrast against
  the accent fill.
- Word-frequency bars paint a visible track; graph nodes give hover
  feedback; the drop overlay animates in.
- Modals/overlays/scrims tokenized (durations, easing, theme-tinted scrim).

## [0.65.0] - 2026-08-15

### Redesigned - Settings dialog
- **Live settings search.** A search field in the settings header filters
  across every panel as you type — matching rows stay visible grouped under
  compact section labels, everything else hides, and an empty state shows
  when nothing matches. Esc or clearing restores the category view;
  clicking a category always exits search first.
- **Proper panel headers.** Every category screen now opens with a real
  title and one-line description (General, Appearance, Editor, Features,
  Shortcuts, Tips, Changelog, About) instead of a small uppercase tag.
- **Grouped sidebar.** Categories are split into "Workspace" and
  "Reference" groups with a refined active state (elevated pill + accent
  edge marker).
- **Icon-only header actions.** Export / Import / Reset are compact icon
  buttons with tooltips; Reset still reads as destructive on hover.
- **Polished controls.** Larger iOS-style toggles with hover/press states
  and the app-wide focus halo; softer translucent setting cards with
  hairline row separators and gentler hover; styled inline `code` inside
  setting descriptions.
- **Reference panels rebuilt.** Shortcuts render as cards with hover rows
  and a key/description split; Tips get accent markers; About gains a
  surface card with a soft accent halo behind the logo.
- Dialog widened to 920px so the theme grid breathes; responsive layout
  updated for narrow windows (search wraps to its own row).

### Redesigned - Theme picker
- Theme cards now preview each scheme as a miniature mdpeek window: title
  bar with traffic lights and an active-tab pill, an accent-colored
  heading line, two body-text lines, and three palette chips (surface ·
  foreground · accent) — so each theme reads at a glance before clicking.
- Active card shows a full accent ring; hover lifts with a shadow.

### Changed - All 11 themes refined
- Systematic palette pass on every theme (Light, Dark, Solarized Light/
  Dark, Dracula, Nord, GitHub, GitHub Dark, Tokyo Night, Catppuccin, OLED):
  `--border-subtle` now sits strictly between the surface and border steps
  so hairlines are visible on every theme (previously several dark themes
  reused the surface color, making card separators invisible); hover/active
  surface ramps got a clearer step; muted text brightened on dark themes
  for comfortable description contrast; code backgrounds tuned.
- Theme preview swatches now sample the refined palettes (and fixed Dark /
  GitHub / GitHub Dark / Catppuccin previews that were showing another
  theme's colors).

### Added - Under the hood
- Settings filter logic extracted to `src/lib/settings-search.js` with
  jsdom unit tests (7 new) covering filter, empty state, and the
  clear/restore path.
- Dev shim: `?panel=` URL param deep-links a settings category for
  deterministic browser previews; runtime error collector for debugging.

## [0.64.0] - 2026-08-14

Terminal overhaul, with techniques borrowed from Terax
(github.com/crynta/terax-ai, Apache-2.0 — same Tauri 2 + portable-pty +
xterm.js stack). No Terax code is included; the approaches were re-implemented
for mdpeek's architecture.

### Added - Terminal
- **In-terminal search (Ctrl+F).** Find bar in the terminal header with
  live-as-you-type matching, prev/next navigation (Enter / Shift+Enter), Esc
  to close, and match highlighting via the xterm search addon. Seeded from
  the current selection when text is highlighted.
- **GPU-accelerated rendering** via the xterm WebGL renderer — noticeably
  smoother scrolling and output on large builds/logs. Silently falls back to
  the DOM renderer when WebGL is unavailable, and recovers from GPU context
  loss by disposing the addon mid-session.
- **Live working-directory tracking.** OSC 7 / OSC 9;9 sequences emitted by
  shells (pwsh with shell integration, git-bash, WSL prompts) now update the
  PWD readout in the terminal header as you `cd` around; new tabs and
  restarted shells launch in the last known directory instead of the
  explorer root.
- **Live tab titles.** OSC 0/2 title sequences rename the terminal tab
  (truncated to 24 chars), so long-running commands and custom prompts label
  their own tab.
- Scrollback raised to 10,000 lines.

### Changed - Terminal
- **Enter restarts a dead shell.** When the shell exits, the tab stays open
  with a clear `[process exited (code N) — press Enter to restart]` line and
  the real exit code; pressing Enter respawns the shell in place with
  scrollback preserved, instead of leaving a dead pane.
- **Safe multi-line paste.** Ctrl+V now routes through xterm's bracketed-
  paste path, so multi-line pastes arrive as one block instead of being
  executed line-by-line.
- `TERM=xterm-256color` is now set on the child environment, so tools emit
  true-color output and modern TUIs render correctly.
- UTF-8 decoding across read-buffer boundaries via an incremental carry
  decoder — multibyte characters split across chunk reads no longer render
  as mojibake.
- Custom shell overrides (terminal shell setting) are honored when spawning.

## [0.63.0] - 2026-08-14

### Redesigned - Welcome screen ("quiet hero")
- The welcome screen is now a centered hero column instead of a two-column
  card: large app mark with a soft accent halo, hero-scale title (30px,
  tightened tracking), and ambient accent glows bleeding in from the top
  corners (tinted per theme via `--accent-soft`).
- Primary actions are a 2×2 grid of cards — icon in a tinted tile, label,
  one-line hint, and shortcut chip. "Open File" gets a gradient accent
  treatment with a colored glow shadow.
- Recents live in a floating panel beneath the actions (capped height,
  scrolls) with soft accent-tint hover rows; the shortcut footer is centered.
- The whole column enters with a staggered rise animation (60ms per block),
  fully disabled under `prefers-reduced-motion`.
- Fully responsive: single-column actions under 640px, compressed hero on
  short viewports (≤600px / ≤480px breakpoints preserved).

### Improved - Calmer app chrome
- The glass header gains a faint top-edge highlight so it reads as a lit
  slab (macOS/Linear-style glass).
- Toolbar button clusters are translucent recessed wells instead of
  hard-bordered boxes — fewer hard lines across the header.
- Settings → Appearance theme swatches are taller (62px) with three window
  dots and a content preview that lifts on hover, so each card reads as a
  tiny app window.

### Improved - Richer rendered-markdown typography
- Headings: tightened tracking on display sizes, calmer margin rhythm.
- Blockquotes: accent side-stripe over a soft tint (was a full border).
- Tables: softer inner hairlines, header band with a stronger bottom rule,
  and row hover for tracking long tables.
- `hr` renders as a centered fading hairline; inline code is a softer pill;
  images get larger radii plus a soft shadow.

### Fixed - OLED theme contrast
- Muted/secondary text and borders were too dim against the true-#000 base;
  both lifted to comfortable contrast levels.

### Added - Developer preview shim
- `src/dev-shim.js` (dev-only; no-ops in real Tauri builds) lets the full UI
  boot in a plain browser — previously `getCurrentWindow()` aborted module
  execution, leaving a blank page in `vite dev`. Supports `?theme=…`,
  `?settings=1`, and `?doc=1` (seeds a sample document) for deterministic
  UI screenshots and visual regression checks.

## [0.62.2] - 2026-08-14

### Fixed - Markdown rendered as raw source in lists
- **Root cause:** the emoji shortcode extension overrode marked's global
  `text` renderer hook and returned plain text for every token. List-item
  bodies arrive as text tokens carrying nested inline tokens; the default
  renderer parses those with `parser.parseInline`. The override skipped that
  branch entirely, so **every list item in every document rendered its inline
  markdown as literal source** — `**bold**`, `` `code` ``, `[links]`, and
  `*italics*` all showed raw since v0.36.0.
- The renderer now preserves the nested-tokens branch (parseInline) and runs
  emoji replacement on the result, so `:rocket:` shortcodes keep working both
  in paragraphs and inside list items. Regression tests added covering bold,
  code, links, italics, and emoji in unordered and ordered list items.

### Improved - Settings dialog UI
- Header action buttons (Export / Import) no longer flash destructive red on
  hover — only "Reset to default" reads as a destructive action now.
- Category sidebar is a recessed pane with a hairline divider (macOS System
  Settings style) instead of floating buttons on the modal background.
- Stacked setting cards within a panel have breathing room between them
  instead of merging edge-to-edge.
- Panel section labels are uppercase with a divider rule; content pane
  contains overscroll.

## [0.62.1] - 2026-08-14

### Added - UI polish pass
- **New "OLED Black" theme.** True `#000` base for OLED displays (every
  previous dark theme was at least `#1c1c1e`, so panels still glowed).
  Near-black elevated surfaces, brightened accent, registered in all theme
  lists (settings grid + swatch, hljs mapping, Excalidraw/tldraw dark sets,
  per-doc pin prompt).
- **Global keyboard focus rings.** One `:focus-visible` rule now covers every
  interactive control in the app (previously only 8 scattered rules existed —
  keyboard users got almost no focus feedback). Uses the theme accent.

### Changed - Consistency & micro-interactions
- **Tactile button press feedback**: a subtle fast scale-down on `:active` for
  every button without its own press style (zero-specificity `:where()` rule,
  so existing styled buttons are untouched). Disabled under
  `prefers-reduced-motion`.
- **Icon consistency**: replaced the literal `✕`/`×`/`+`/`▶`/`⏸` text glyphs
  (collab pill, pomodoro toggle, editor outline/doc-stats close buttons,
  terminal actions) with lucide-style inline SVGs matching the rest of the
  app. The pomodoro play/pause now swaps SVGs instead of text glyphs.
- **Terminal action buttons** restyled to match the `.tool-btn` vocabulary
  (consistent sizing, hover surface, transitions).
- **Welcome screen**: brand title hierarchy strengthened (24px/700), tagline
  promoted to secondary color, recents rows get a hover surface lift + accent
  left rail, tab hover→active state changes now transition smoothly.
- File-tree empty state no longer uses inline styles (moved to CSS classes).

### Fixed
- **Welcome screen version badge showed a hardcoded `v0.29.2`** — never
  updated since v0.29. Now renders the actual build version from package.json.


## [0.62.0] - 2026-08-14

### Added - Advanced markdown features
- **YAML front matter now renders as a metadata table.** A leading
  `--- … ---` block is extracted before rendering (previously it leaked into
  the preview as a broken `<hr>` plus raw `key: value` text) and displayed as
  a compact themed key/value table at the top of the document. Supports
  strings, quoted strings, booleans, numbers, dates, inline `[a, b]` arrays,
  CRLF files, comments, and duplicate keys; tag-like keys render as accent
  pills. Pure new module `src/lib/frontmatter.js`.
- **Custom heading IDs (Pandoc/Obsidian syntax).** `## Heading {#my-id}` now
  uses `my-id` as the anchor (shown/stripped from the rendered text, deduped
  across the doc). Headings without a custom id keep the GitHub-style
  auto-slug; heading anchor links and `[[toc]]` pick custom ids up
  automatically.
- **Code fence filenames and line highlighting.** ```` ```js title="app.js"
  {1,3-5} ```` renders a filename header bar on the block (Docusaurus/Nextra
  convention; a bare ```` ```js app.js ```` or quoted `'app.js'` works too)
  and highlights the given lines with an accent tint + left bar. The language
  badge is suppressed when a title bar is present.
- **Embedded video cards.** A bare YouTube or Vimeo link alone on a line
  (including `youtu.be` short links and `?t=30s` start times) renders as a
  responsive 16:9 embedded player card. Implementation creates the iframe in
  the live DOM after sanitization — no DOMPurify exception — with a strictly
  validated video-id regex, always `youtube-nocookie.com`/`player.vimeo.com`
  srcs. Labeled links (`[watch this](…)`) and prose mentions stay links.

### Fixed - Alert callouts render correctly
### Fixed - Alert callouts render correctly
- **GFM alert callouts no longer show a stray blank line at the top of the
  body.** With `breaks: true`, marked splits the `> [!NOTE]` marker line from
  the body with a `<br>` token; the alert renderer stripped the marker text
  but left the `<br>`, so every callout started with an empty line. The `<br>`
  immediately following the marker is now dropped.
- **Custom alert titles now render in the callout header instead of leaking
  into the body.** `> [!TIP] Pro tip` previously showed the title as "TIP"
  and "Pro tip" as body text. Text after the marker on the same line is now
  used as the header title (HTML-escaped), matching GitHub. This also fixes
  mkDocs `!!! type "title"` admonitions and multi-paragraph callouts, which
  flow through the same renderer.

## [0.61.4] - 2026-08-08

### Fixed - Links now visible in all file types
- **Code files (`.py`, `.sh`, `.js`, `.json`, config files, etc.) now render
  clickable links.** Previously, opening a non-markdown source file showed bare
  `http://...` URLs as plain colored text with no link at all — `renderCode`
  only syntax-highlighted, it never linkified. Added a URL linkifier
  (`linkifyCodeUrls`) that runs on the already-highlighted HTML, carefully
  skipping tag interiors so it only wraps actual text-node URLs (never doubles
  up URLs inside attributes). Matches what GitHub does on code file views.
  Trailing punctuation (`.`, `,`, `)`) is stripped from the href. Added
  `.code-viewer a` styling (dotted underline, accent color) so the links are
  visible without disrupting the monospace code layout.
- **Exported HTML files now underline links.** The standalone HTML export
  (`Export to HTML`, `Open in browser`) used `a { text-decoration: none }`,
  so links in exported files were invisible in the same low-contrast themes.
  Now matches the in-app underline style.
- **In-app changelog dialog now underlines links.** `.changelog-body a` had
  `text-decoration: none`; now underlined consistently with content links.

## [0.61.3] - 2026-08-07

### Fixed - Links invisible in rendered markdown
- **Links were effectively invisible in several themes.** Content links
  (`[text](url)`, autolinks `<http://...>`, bare URLs) had `text-decoration: none`
  and relied solely on the theme's accent color for visibility. In themes where
  the accent color is close to the body text color, links became indistinguishable
  from plain text - most visibly in Nord (pale cyan `#88c0d0` on near-white
  `#eceff4`) and Dracula (lavender on off-white). Links now render with a
  subtle underline by default (45% accent opacity) that brightens to full accent
  on hover - matching the convention every doc site (GitHub, MDN) uses. Internal
  document links (`*.md`) keep their existing dashed border-colored underline.

## [0.61.2] - 2026-08-07

### Fixed - Markdown rendering
- **A single Enter now creates a line break in the preview.** This was the most
  common "rendering is broken" symptom: type two lines separated by one Enter,
  and the preview ran them together into one line. The parser (marked) was
  running in GitHub-strict mode where a single newline is invisible and you had
  to end each line with two spaces or leave a blank line. Switched to
  `breaks: true`, matching the behavior users expect from a note app (Obsidian's
  default, Notion, Discord, Typora) - press Enter once, see a line break. Two
  newlines still make a new paragraph; newlines inside code blocks/inline code
  are unaffected.
- **Render failures no longer blank the pane.** Both render paths (view mode in
  `viewer.js` and the edit-mode live preview in `editor.js`) called the parser
  with no error handling, so a thrown error on a malformed document left the
  preview completely blank with no explanation - reading exactly as "rendering
  is broken." Now: view mode shows a visible "Couldn't render this document"
  banner with the error; the live preview keeps the last valid render on a
  transient parse error instead of flashing. Errors are logged to the console.

## [0.61.1] - 2026-08-07

### Fixed - Keyboard shortcuts (Windows)
- **`Ctrl+,` to open Settings didn't work** - the shortcut was listed in the
  Settings > Shortcuts help table but had no keydown handler, so pressing it
  did nothing. Added the handler (capture phase, alongside `Ctrl+O`/`Ctrl+S`).
  Also added the `Ctrl+,` hint to the "Open settings" command-palette entry so
  it now appears in the cheat-sheet picker.
- **macOS key symbols shown on a Windows-only app** - three shortcut badges
  in the UI used `⌘`/`⇧` symbols that don't exist on Windows keyboards, so the
  advertised shortcuts looked unreachable:
  - The topbar command pill showed `⌘K`, which is doubly wrong: the app has
    no `Ctrl+K`→palette binding (`Ctrl+K` inserts a markdown link in the
    editor), and the pill's own tooltip already said `Ctrl+Shift+P`. Now shows
    `Ctrl+Shift+P`, matching the real binding and the tooltip.
  - The "Reading mode" context-menu hint showed `⇧⌘R` → now `Ctrl+Shift+R`.
  - The "Kanban board" context-menu hint showed `⇧⌘K` → now `Ctrl+Shift+K`.
- **`Ctrl+K` (insert link) was undocumented** - the editor binding exists
  (wraps the selection as `[text](url)`, pre-filling the URL from the
  clipboard when one is copied) but was missing from the editor-shortcuts
  help table. Added it.

### Notes
- Every one of the app's 21 `keydown` handlers already accepted both Ctrl and
  Cmd (`e.ctrlKey || e.metaKey`), so the *functional* shortcut handling was
  correct on Windows - the fixes here close the gap between what the UI
  advertised and what actually fired.

## [0.61.0] - 2026-08-05

### Fixed - TLDraw rendering
- **TLDraw canvas overlapped the TOC sidebar** - the `.tldraw-host` used
  `position:absolute; inset:0` to give TLDraw's `width/height:100%` root a
  concrete ancestor height. That sized the canvas, but pulled the host out of
  the `#view-mode` flex ROW, so the canvas filled the whole view-mode box and
  painted OVER the still-open TOC sidebar. Every other viewer (Excalidraw
  included) sits to the right of the TOC, so TLDraw tabs rendered misaligned
  and wider than expected. Switched `.tldraw-host` to the same flex-column
  pattern `.excalidraw-host` already uses: the host stays as the flex-row item
  to the right of the TOC, and the TLDraw wrapper resolves a real height via
  `flex:1; min-height:0` (no definite-percentage parent needed). No blank
  canvas, no sidebar overlap.

## [0.60.0] - 2026-08-03

### Fixed - bug fixes across renderer, main, backend, and TLDraw

- **TOC anchor links broken for duplicate headings** - the TOC slug dedupe produced -1 for the first duplicate but the actual heading IDs use uniqueSlug() which yields -2. Links pointed at wrong anchors. Now matches uniqueSlug exactly.
- **Prose highlights and word-frequency died after first render** - enhanceProseHighlights/enhanceWordFreq set gate flags on the container DOM node, but el.readerArticle is reused across renders via innerHTML replacement. The flag persisted while children were replaced, silently killing both features on every document after the first. Removed the stale gate flags.
- **TOC sidebar scroll jank on long docs** - updateActiveTocLink ran on every scroll tick and called scrollIntoView with smooth behavior, re-triggering animation every frame. Now rAF-gated + 150ms throttled with instant scroll.
- **Topbar version label never set** - getVersion() used el.update (undefined - no such element). Now uses el.updatesCurrent.
- **Open-file listener crash on bad payload** - destructured event.payload with no guard; a null/missing payload threw an uncaught TypeError. Wrapped in try/catch.
- **Two init-crashing addEventListener** - settings-notes-pick and settings-autosave had no null guard; a missing element would throw at module init and break the whole app. Added optional chaining.
- **No file-size guard** - read_file_for_frontend had no size cap. Opening a 20 MB+ file shipped the entire content to the webview and froze the UI. Now returns a clear error above 10 MB.

### Fixed - TLDraw integration

- **.tldr missing from Windows Open With menu** - the NSIS installer registered .md, .txt, .pdf, .excalidraw but skipped .tldr. Double-clicking a .tldr in Explorer did not offer mdpeek. Added ProgID registration + hook.
- **Auto-save fired on pan/zoom** - the store listener had no filter, so camera movements, selection changes, and presence updates all marked the doc dirty and triggered unnecessary saves. Filtered to user document changes only.

### Changed - UI polish

- **Formatting toolbar icons** - replaced the jarring mix of raw text (H1, B, I), Unicode emoji, and HTML tags with clean Lucide SVG icons matching the rest of the app. All 17 buttons now use the centralized icon system.
- **View/edit mode-switch transitions** - switching was a hard display:none cut. Added a 180ms fade+slide entrance animation mirroring the reader-mode animation. Honors prefers-reduced-motion.
- **Toast centering bug** - the toast had left:50% but no transform:translateX(-50%) in the base rule. After the entrance animation ended, every toast jumped off-center. Also added exit fade-out animation, severity auto-detection, max-width cap, and longer timeout for errors.
- **Global selection color** - text selection in rendered docs, TOC, and modals used the OS default blue. Added themed selection across the whole app.
- **kbd element styling** - keyboard key tags in rendered markdown were completely unstyled. Added a bordered key-cap style.
- **Responsive header** - the main chrome had zero responsive behavior. Added 3 breakpoints that progressively collapse non-essential chrome on narrow windows.
- **Spacing scale** - introduced sp-0 through sp-8 design tokens for consistent spacing rhythm.
- Slimmer scrollbars (10px to 8px), scroll-padding-top on document panes so anchor jumps leave breathing room.

### Tests
- All 58 test files (1257 tests) passing.

## [0.59.0] - 2026-08-02

### Changed — Package dependency upgrades

- **Modernized core dependencies.** Upgraded `dompurify` (3.4.12), `lucide` (1.28.0), `marked` (18.0.7), `pdfjs-dist` (6.2.108), and `vite` (8.2.0).
- Verified zero regressions across all markdown parsing, PDF rendering, icon set, and build pipeline features.

### Tests
- All 58 test files (1257 tests) passing cleanly on updated dependency stack.

## [0.58.0] - 2026-08-02

### Added — Table of Contents generator & document export pipeline

- **Table of Contents Generator.** New `Insert Table of Contents` command palette action (`src/lib/toc.js`) parses markdown heading hierarchy (`#` to `######`), generates clean GitHub-compatible anchors, and inserts an indented TOC list at the caret position.
- **Document Export Utilities.** Pure export formatting (`src/lib/doc-export.js`) for stripping YAML frontmatter headers and normalizing GFM task list markers (`[ ]` → `☐`, `[x]` → `☑`).

### Tests
- `test/toc.test.js` (7) — slugify HTML/special chars, extractHeadings fence isolation, generateTocMarkdown formatting.
- `test/doc-export.test.js` (6) — stripFrontmatter header removal, convertTaskMarkers unicode/plain conversion, prepareExportText pipeline.

## [0.57.0] - 2026-08-02

### Added — PDF navigation toolbar & Code block copy buttons

- **PDF Navigation & Page Jump Bar.** When opening any PDF document, a sticky navigation header provides instant page jump (`Page [input] / N`), direct Previous/Next page controls, and active page status.
- **Code Block Copy Button.** Rendered Markdown fenced code blocks now feature a slick one-click `Copy` button in the top-right corner with smooth `✓ Copied` status feedback.

### Tests
- `test/code-copy.test.js` (7) — extractCodeText, enhanceCodeBlocks DOM injection, click delegation, idempotency.
- `test/pdf-nav.test.js` (10) — clampPage boundary rules, calculateActivePage ratios, calculateZoomScale bounds.

## [0.56.0] - 2026-08-02

### Added — password-protected PDF support

Encrypted PDFs now open after unlocking. Previously, opening a password-
protected `.pdf` rejected `getDocument` with a `PasswordException` and rendered
the generic "Could not load PDF" banner — the document was unreachable. Now the
viewer catches that exception, shows a centered unlock card, and retries the
load with the entered password.

- **Unlock prompt.** A `🔒 Password required` card with a masked password field.
  Enter unlocks, Esc / Cancel aborts. A wrong password re-prompts with
  "Incorrect password. Try again." and loops until the right one is supplied or
  the user cancels.
- **Cancel is clean.** Cancelling the prompt shows "PDF not opened (cancelled)"
  instead of a fake load error; closing the tab mid-prompt resolves the pending
  prompt so the load loop short-circuits (no orphaned promise, no scary banner).
- **Pure error classification.** The decision to prompt vs. surface a real
  error is a new pure, unit-tested `src/lib/pdf-auth.js`
  (`classifyPasswordError` → `'need'` / `'incorrect'` / `null`), so the
  branching matches pdf.js's `PasswordException` codes
  (`NEED_PASSWORD` = 1, `INCORRECT_PASSWORD` = 2) without coupling the test to
  pdf.js. The retry loop + prompt UI live in `src/views/pdf-viewer.js`.
- The password is used only in memory for the `getDocument` call; it is never
  persisted, logged, or written to disk.

### Tests
- `test/pdf-auth.test.js` (6) — `classifyPasswordError`: NEED/INCORRECT codes,
  unknown code fallback, non-password errors → null, falsy/malformed input
  safety, code-without-name not treated as a password error.

## [0.55.0] - 2026-08-02

### Added — capture, streak, word-frequency, editor folding

A four-feature batch landing the approved v0.55.0 specs together. Each is
independent and individually gated; all reuse existing modules and the
pure-helper + jsdom-DOM convention. Every feature is additive (no existing
behavior changed).

**Quick-capture inbox (`Ctrl+Shift+I`)**

- **A frictionless capture primitive.** Hit `Ctrl+Shift+I` anywhere in the app
  and a tiny HUD slides in top-center: one input, a hint line, the destination
  shown faintly. Type a thought / task / link, press Enter, and it appends to
  today's daily note (`YYYY-MM-DD.md`) under a `## Inbox` heading, timestamped.
  The HUD vanishes — two seconds of chrome, then it's gone. It *feeds* the
  existing daily-notes and Tasks features rather than competing with them:
  captured `- [ ]` items show up in the Tasks view.
- **Task/bullet preservation** — if the input starts with a task marker
  (`- [ ]`, `* [x]`, …), the marker is preserved and the timestamp inserted
  after it so the entry stays discoverable. Multi-line capture (Shift+Enter)
  indents continuation lines.
- **Robust injection** — appends under an existing `## Inbox` heading, replaces
  the daily-note starter's empty `## ` heading, or seeds a fresh heading as
  needed; idempotent across repeated captures (never two headings). On capture
  failure the HUD keeps the user's text intact so nothing is lost.
- Backed by a pure, unit-tested `src/lib/capture.js` (`formatEntry` /
  `injectInbox`) + a new transient `src/views/capture-hud.js`. Gated by a
  **Quick capture** feature flag (default on; suppressed under Minimal mode).

**Writing-day streak chip**

- **A tiny reward loop for capture + daily-note saving.** Any day you save a
  daily note **or** fire quick-capture counts as a "writing day"; consecutive
  days build a streak shown as a `🔥 N` chip in the **existing** status bar
  (zero new chrome). Invisible until you have a 2+ day streak, so it earns its
  place rather than adding permanent noise.
- **Midnight-rollover safe** — the streak anchors on yesterday at 00:01 before
  you've written today, so the visible count never drops to 0 the moment you
  cross midnight. Day stamps are local time, matching the daily-note idiom.
- Backed by a pure, unit-tested `src/lib/streak.js` (`markWritingDay` /
  `currentStreak` / `bestStreak` / `formatStreakChip`). No feature flag (it's
  invisible until you have a streak).

**Word-frequency analysis**

- **A distinct readability axis.** Where prose highlights (v0.53) mark *hard*
  (3+-syllable) words, this marks *repetitive* words. A *Toggle word-frequency
  underline* command wraps 5+-use words in an amber dotted underline (distinct
  from prose's tip-green, so the two never read as the same affordance and can
  stack). Skips code blocks, tables, alert callouts, and headings — only body
  prose is marked. Idempotent across re-renders.
- **A *Word frequency…* command** opens a popover ranking the document's
  top-20 words by frequency, with a proportional bar per word. Code/stopwords/
  single letters are excluded from both surfaces.
- Backed by a pure, unit-tested `src/lib/wordfreq.js` (`tokenize` /
  `wordFrequencies` / `overusedWords` / `topWords` / `findWordsInText`), a new
  `enhanceWordFreq` step in `enhanceDom` (mirroring `enhanceProseHighlights`),
  and a new modal `src/views/wordfreq-popover.js`. Gated by a **Word frequency**
  feature flag (default on; suppressed under Minimal mode).

**Editor region folding**

- **Fold/unfold markdown sections in the editor.** A `▸`/`▾` caret in the
  editor gutter collapses a heading's section; clicking again unfolds. The
  folded region is covered by a single `⌄ N lines folded` chip. Folding an h2
  hides everything until the next h1/h2, including nested h3+ — matching the
  rendered-view semantics. h1 is foldable too (top-level collapse).
- **Source-of-truth preserved.** The textarea always holds the full, true
  source — folding is purely a visual overlay. Saving always writes the
  complete document; editing outside a fold never corrupts hidden text;
  unfolding is instant and lossless. Stale fold state is reconciled away when
  the doc is edited (heading line no longer exists → entry dropped).
  Fold state is per-document and in-memory (not persisted across restarts),
  matching the rendered-view cache behavior.
- Reuses `extractHeadings` from `editor-logic.js` so "where does this section
  end?" agrees with the jump-to-heading picker. Backed by a pure, unit-tested
  `src/lib/fold.js` (`sectionRanges` / `foldedLineSet` / `foldedLineCount`)
  and gutter-caret + overlay integration in `src/views/editor.js`. No feature
  flag — a core editing affordance, like the rendered-view folding.

### Tests
- `test/streak.test.js` (21) — markWritingDay idempotency + persistence +
  corrupt-store recovery; currentStreak consecutive counting + midnight anchor;
  bestStreak across gaps; formatStreakChip bands.
- `test/capture.test.js` (26) — formatEntry (task/bullet/plain/multi-line/CRLF
  + timestamp format), injectInbox (rules 1–4 + round-trip invariant, no
  duplicate headings).
- `test/capture-hud.test.js` (8) — HUD DOM smoke: autofocus/Enter/Esc/
  Shift+Enter, empty-submit no-op, failure keeps text, disabled-during-save.
- `test/wordfreq.test.js` (36) — tokenize (markdown/code/stopword/CJK),
  frequencies + ties, overused threshold, topWords cap, findWordsInText
  whole-word + case-insensitive.
- `test/wordfreq-dom.test.js` (10) — enhanceWordFreq wrapping, default-off,
  code/table/callout skips, coexistence with prose highlights, idempotency.
- `test/wordfreq-popover.test.js` (7) — ranked list render, empty state,
  bar scaling, click delegation, HTML-escape.
- `test/fold.test.js` (23) — sectionRanges (flat/nested/h1/fence-safe/EOF),
  foldedLineSet (heading stays visible, nested hide, union, stale no-op),
  foldedLineCount.
- `test/editor-fold.test.js` (11) — gutter carets, fold/unfold via caret +
  chip, dimmed body rows, toggleFoldAtCaret, unfoldAll, stale-state reconcile,
  fence-safety, and the CRITICAL invariant: `textarea.value` is unchanged
  before/during/after folding.
- `test/minimal.test.js` (+2) — `capture` and `wordfreq` ∈ MINIMAL_SUPPRESSED
  (16 non-core features), suppressed under Minimal / restored when off.
- Existing 1077 tests stay green (1221 total).

## [0.54.0] - 2026-07-31

### Added — Minimal mode

mdpeek had grown ~14 opt-in features. Each was individually togglable, but there
was no "make it all go away" switch, and the app had drifted from its
*featherlight Markdown viewer* soul. Minimal mode is that switch: **ON = a pure
reader/editor; OFF = every feature you've enabled comes back.** Nothing is
deleted — it's a reversible visibility toggle, not a cut.

- **One switch rules them all.** Settings → Features now leads with a **Minimal
  mode** master toggle. When on, the 14 individual feature checkboxes grey out
  and every non-core surface disappears: the terminal drawer, the Workspace hub
  (board/calendar/tasks/review/graph), Pomodoro, collaboration, presentation
  mode, snippets, daily notes, autocomplete, the table editor, prose highlights,
  the readability score, and OS notifications. What remains is the document job —
  open/read/edit/save, tabs, file explorer, find & replace, TOC, reading mode,
  themes. The whole hub is sealed at a single chokepoint (`openKanban`), so no
  command, shortcut, or status pill leaks through.
- **New installs start in Minimal mode** for a featherlight first impression;
  existing users keep their setup and discover the toggle in Settings.
- The whole feature hinges on one authoritative, Minimal-aware predicate
  (`featureOn`) in a new pure, unit-tested `src/lib/minimal.js`, so suppression
  propagates from the root instead of being patched at 14 sites. A `body.minimal-
  mode` class is the visual reset hook.

This is a perceived-weight reduction (code stays, the binary is unchanged),
exactly what the product asks for: *chrome recedes.*

### Tests
- `test/minimal.test.js` (23 tests) — `minimalModeOn` (unset/`'1'`/`'0'`/broken
  storage), `isFeatureOn` suppresses all 14 non-core features under Minimal and
  respects each per-feature flag when off, toggling restores a feature,
  `MINIMAL_SUPPRESSED` contains exactly the 14 names and excludes core.
- Existing 1054 tests stay green (1077 total).

## [0.53.0] - 2026-07-31

### Added — prose highlights (visual readability)

The readability score (v0.50.0) tells you *that* a document is hard to read;
this release shows you *where*. A visual overlay that points at the jargon and
the dense paragraphs right in the rendered text.

- **Underline hard words and tint hard paragraphs.** Run **Toggle prose
  highlights** (Ctrl+Shift+P) and the rendered view (and Reading Mode)
  underlines every 3+-syllable word with a dotted line and tints paragraphs
  that read as difficult — those where sentences run long *and* the complex-word
  ratio is high. Toggle off to read. Code blocks, inline code, tables, and alert
  callouts are left untouched; only real prose is marked.
- Reuses the existing `countSyllables` heuristic so "complex" means the same
  thing here as it does in the stats panel's "Complex words (3+ syl)" metric.
  Backed by a new pure, DOM-free, unit-tested `src/lib/prose.js`
  (`isComplexWord` / `findComplexWords` / `isDenseParagraph`) wired in as a new
  `enhanceProseHighlights` step in `enhanceDom`. Distinct from the
  `==highlight==` `<mark>`: a dotted underline (tip-green) rather than a yellow
  background, so the two never read as the same affordance.
- Opt-in (default off) and gated by a **Prose highlights** feature flag
  (Settings → Features). Idempotent across re-renders.

### Tests
- `test/prose.test.js` (16 tests) — `isComplexWord` (3+ syllables, hyphenated/
  apostrophe words, rejects numbers/CJK/punctuation, safe on empty),
  `findComplexWords` (offset correctness, skips non-Latin, non-overlapping,
  consistency with `isComplexWord`), `isDenseParagraph` (dense flag, word-floor
  guard, long-but-simple not flagged, run-on flagged, CJK/empty safe).
- `test/prose-dom.test.js` (8 tests) — the `enhanceProseHighlights` DOM pass:
  wrapping, default-off, inline-element preservation, code/table/callout skips,
  `.prose-dense` add + not-on-short, idempotency.
- Existing 1030 tests stay green (1054 total).

## [0.52.0] - 2026-07-31

### Added — visual Markdown table editor

Markdown tables are the fiddliest thing to edit by hand — adding a column
forces re-padding every row, alignment markers (`:--:`) are error-prone, and
reordering rows/columns is a chore. mdpeek already navigated, sorted, and
formatted tables; this release adds a full **visual grid editor**.

- **Edit a GFM table without touching the pipes.** Put the caret inside a
  Markdown table and run **Edit table visually…** (Ctrl+Shift+P) to open a
  modal grid. Edit cell text directly, add/remove/move rows and columns, and
  cycle per-column alignment (none / left / center / right). **Use this
  version** rewrites the table block in the source with correct padding and
  alignment markers — the surrounding text is untouched, and the doc is marked
  dirty. Navigate cells with Tab, the arrow keys, and Enter (Enter on the last
  row appends a new one). Esc closes without changes.
- Reuses the table-parsing primitives already in `editor-logic.js`
  (`detectTableBlock` is now exported for sharing) so "is the caret in a
  table?" agrees with the existing Format/Sort table commands. Backed by a new
  pure, DOM-free, unit-tested `src/lib/table.js` (parse/emit + row/column/
  alignment ops) and a new modal `src/views/table-editor.js`.
- Gated by a **Table editor** feature flag (Settings → Features, default on);
  the palette entry only appears when the caret is actually inside a table.

### Tests
- `test/table.test.js` (31 tests) — parseTable (null cases, alignment read-back,
  escaped-pipe preservation, ragged-row normalization, block offsets),
  emitTable (determinism, min-3-dash delimiters, alignment markers, escaped
  pipes), all ops (add/remove/move rows & columns, setAlign, setCell), and a
  parse→op→emit→parse invariant cycle.
- `test/table-editor.test.js` (7 tests) — DOM smoke for the modal: rendering,
  cell seeding, onApply emit, row remove, alignment cycling, +row append,
  no-model guard.
- Existing 992 tests stay green (1030 total).

## [0.51.0] - 2026-07-29

### Added — desktop notifications + snapshot diff view

Two features that round out existing subsystems: OS notifications for the
events that matter when the app is backgrounded, and a real diff view so
version history is actually reviewable.

**Desktop (OS) notifications**

- **Native notifications for background events.** Pomodoro phase completion,
  finished exports (HTML/PDF/text), and files changed on disk while you have
  unsaved edits now fire OS notifications (with sound + action-center entry),
  not just in-app toasts that are invisible when minimized to tray. Opt-in via
  **Settings → General → Desktop notifications** — enabling it prompts for the
  OS permission up front. Backed by `tauri-plugin-notification` and a new
  fail-safe wrapper (`src/lib/notify.js`) that degrades silently to a toast if
  the permission is denied or the plugin is unavailable.

**Snapshot diff view**

- **Compare a saved version against the current document.** The new
  **Compare version…** command lists a doc's snapshots; picking one opens a
  side-by-side diff (current on the left, snapshot on the right, scroll-synced,
  with `+`/`−` line tinting and a `+N −M` summary). Click **Use this version**
  to adopt the snapshot's text into the editor (marked dirty — save to confirm).
  Backed by a new pure LCS line-diff (`src/lib/diff.js`) + a new modal viewer
  (`src/views/diff-viewer.js`). The existing **Restore version…** (open whole
  snapshot) is unchanged.

### Tests
- `test/diff.test.js` (16 tests) — LCS diff: identical/add/del/mixed/empty,
  trailing-newline handling, interleaved changes, stat counts.
- `test/notify.test.js` (14 tests) — opt-in gate, permission flow, denied,
  error-swallowing, default title.
- Existing 962 tests stay green (992 total).

## [0.50.0] - 2026-07-29

### Added — graph view, readability scoring, find-in-folder

A note-graph visualisation leads this release, plus a readability score in the
stats panel and a first-class shortcut for searching across the open folder.
All three reuse existing modules (link extraction, stats, the folder-search
view) rather than introducing new dependencies.

**Note graph view**

- **See how your notes connect.** A new **Graph** tab in the Workspace hub reads
  every markdown note under the open folder, builds a node/edge map from the
  existing link parser (`[[wiki]]` and `[text](file.md)` links), and renders an
  interactive SVG. Node size scales with how many links a note has; unlinked
  notes are dimmed. Click a node to open the note and close the hub. Use the
  Refresh button to re-scan after editing notes.
- The layout is a deterministic degree-weighted circle (the most-connected note
  sits centre, the rest on concentric rings) — no force-directed simulation, so
  it's stable and instant. Backed by a new pure, unit-tested `src/lib/graph.js`
  (`buildGraph` + `circleLayout`) and a new recursive `walk_notes` Rust command.
- Gated by a **Graph view** checkbox in Settings → Features.

**Readability score**

- **A Readability subsection in the document-statistics panel** (edit mode)
  shows the Flesch Reading Ease score (with a plain-language label — "Easy",
  "Standard", "Difficult"…), the Flesch-Kincaid U.S. grade level, average
  syllables per word, and a count of complex (3+ syllable) words. Toggle it via
  the **Toggle readability score** command. Backed by a new pure, unit-tested
  `src/lib/readability.js`.

**Find in folder**

- **Search across every file in the open folder** with `Ctrl+Shift+F` or the
  **Find in folder…** command — a first-class entry point to the content search
  (grep) that already powered backlinks and tags. Requires a folder to be open
  in the explorer.

### Tests
- `test/graph.test.js` (20 tests) — `buildGraph` edge extraction, self-loop
  filtering, orphan counting, degree math, malformed-content tolerance;
  `circleLayout` determinism + bounds.
- `test/readability.test.js` (23 tests) — `countSyllables` heuristic, Flesch
  formulas, label bands, markdown/CJK handling.
- Existing 919 tests stay green (962 total).

## [0.49.1] - 2026-07-29

### Fixed — error containment at the edges

A stability audit of `main.js`. The Rust backend (zero `unwrap`/`expect`) and
the persistence layer (already degrades gracefully on corrupt localStorage)
were sound; the gaps were all in *containing* failures so one bad operation
can't break a whole subsystem. Every change below is error-path-only — the
happy path is unchanged.

- **A malformed document no longer leaves its tab blank.** The image, notebook,
  media, and CSV viewer branches in `renderActive()` called their viewers
  inline. The text-based ones (`showNotebook`, `parseCsv`/`renderCsv`) do real
  parsing, so a malformed file threw synchronously and rejected the whole
  `renderActive()` promise — the tab never painted. Each is now wrapped in
  try/catch that renders the shared `.pdf-error` banner (the same affordance
  PDF/Excalidraw/TLDraw use on a failed load) via a new `showViewerError()`
  helper.
- **8 fire-and-forget `renderActive()` calls now log on failure instead of
  producing unhandled rejections.** The render calls in close-tab, close-others,
  snippet-append, collab edit-mode switch, review-checkbox toggle, daily-note
  open/create, and remove-recent had no `.catch()`, so a render throw became a
  silent unhandled rejection with no fallback. (The remaining call sites already
  caught or awaited.)
- **Live-reload survives a corrupt-on-disk change.** The `file-changed`
  listener's trailing `.catch()` only covered *registration* failure; a throw
  inside the callback (malformed CSV/notebook re-parsed on reload, or an
  unexpectedly-shaped event payload) escaped entirely and silently stopped
  live-reload working for that document. The body is now wrapped in try/catch,
  with inner guards on the CSV/notebook reload paths that show an error banner
  instead of throwing.
- **One unreadable file no longer aborts a drag-and-drop batch.** The
  `tauri://drag-drop` loop awaited each path sequentially with no per-path
  guard, so a single unreadable file (permissions, vanished mid-drop) threw and
  skipped opening the rest. Each path is now caught independently with a toast.

## [0.49.0] - 2026-07-30

### Added — new document types, editor power-ups, file-explorer actions, workspace sessions

A batch spanning four themes, all built on existing modules and conventions —
no architectural rework.

**New document types**

- **Jupyter `.ipynb` notebook viewer** — `.ipynb` files now open as a read-only
  cell view: markdown cells render via the existing markdown pipeline, code
  cells (with their outputs — text, base64 images, error tracebacks) render via
  the existing code-highlighter. Handles both nbformat 3 and 4. The notebook
  JSON rides `doc.content` like CSV/code; a corrupt or empty file shows a
  friendly error banner instead of a blank canvas. Notebooks are now greppable
  in folder search.
- **Audio/video media viewer** — `.mp3`/`.wav`/`.ogg`/`.flac`/`.m4a`/`.aac` play
  via `<audio controls>`; `.mp4`/`.webm`/`.mov`/`.avi`/`.m4v`/`.mkv` via
  `<video controls>`. Binary (like images), streamed via the asset protocol.
  Both new types have their own file icons and OS file associations.

**Editor power-ups**

- **Case conversion** — four palette commands transform the selection (or the
  current line for a caret): UPPERCASE, lowercase, Title Case, and tOGGLE cASE.
- **"Wrap with…" picker** — surround the selection with `<kbd>`, a collapsible
  `<details>` block, a fenced code block, or a blockquote, from one palette
  entry. Inline wrappers reuse the existing wrap primitive; the multi-line
  block wrappers are a new `wrapBlock` helper.

**File explorer**

- **New file / New folder** in the tree's context menu — right-click a folder
  to create a new file (opened immediately for editing) or subfolder. Backed by
  a new `create_path` Rust command that never overwrites and trashes nothing.
- **Auto-reveal the active file** — switching tabs now expands the active
  file's ancestor directories (even ones never opened before), highlights its
  row, and scrolls it into view. Also fixes a latent bug where switching tabs
  never updated the tree highlight at all.

**Workspace & UX**

- **Named workspace sessions** — save the current set of open tabs + the open
  folder as a named workspace ("work", "personal", …) and switch between them
  from the palette. Captures and restores the full tab set (re-reading file
  contents from disk on open) plus the explorer root and sidebar visibility.
- **"Show keyboard shortcuts" cheat-sheet** — a searchable, read-only list of
  every command that has a shortcut, auto-generated from the command data.
  Type "save" to find Ctrl+S, etc.

### Tests

- +74 unit tests (`parseNotebook`, `ancestorsUnder`, `convertCase`/`transformCase`/`wrapBlock`,
  `isNotebookPath`/`isMediaPath`, named-sessions store helpers). 919 total, all green.

## [0.48.0] - 2026-07-29

### Fixed — TLDraw & Excalidraw hardening

An end-to-end audit of the TLDraw integration surfaced two concrete data-loss
paths and several rough edges shared with Excalidraw. All are fixed here. Most
fixes improve **both** canvases.

**Data safety**

- **Save-as now offers the right file type** — saving an untitled TLDraw
  (or Excalidraw) tab via Ctrl+S previously opened a Markdown-only dialog
  defaulting to `untitled.md`; accepting it wrote the scene JSON as `.md`,
  which reopened as a broken markdown doc and corrupted on further saves. The
  `save_file_as` command now takes a `kind` and branches the dialog: TLDraw
  tabs get a `.tldr` filter + `untitled.tldr` default; Excalidraw tabs get
  `.excalidraw`. Text docs are unchanged.
- **A `.tldr` that fails to load no longer risks being overwritten with blank** —
  if a saved scene can't be loaded (newer TLDraw schema, corruption), the
  viewer now shows a visible error banner and, critically, `flush()` returns
  the original file content verbatim instead of re-serializing the empty
  store. So a Ctrl+S on a failed-load tab preserves the file rather than
  destroying it.

**Polish**

- **Theme changes no longer remount the TLDraw canvas** — toggling theme on a
  TLDraw tab previously unmounted and remounted the whole React/TLDraw tree
  (flicker + re-ran the snapshot load). `colorScheme` is now held in React
  state and updated in place, matching how Excalidraw handles theme.
- **Find is disabled on canvas tabs** — Ctrl+F on a TLDraw/Excalidraw tab used
  to walk the canvas library's internal UI text nodes and inject `<mark>` into
  its React-managed DOM. Canvas tabs now report a non-searchable `'canvas'`
  mode; Ctrl+F / the Find command show a toast instead.
- **Save button visible for saved canvas tabs** — the toolbar hid Save for all
  canvas tabs even though Ctrl+S worked. A saved `.tldr`/`.excalidraw` now
  shows the Save button (unsaved canvas tabs still hide it, since they use
  save-as).

Verified by the full test suite (845 tests; the fixes are DOM/React
orchestration + a Rust command signature, smoke-tested per the existing canvas
convention).

## [0.47.1] - 2026-07-29

### Fixed — TLDraw didn't work in 0.47.0

The TLDraw integration shipped in 0.47.0 was broken on two counts; both are
fixed here.

- **Blank canvas** — TLDraw's root container is `width/height: 100%` (static
  layout), so it needs an ancestor with a concrete resolved height. The host
  was `height: 100%` of an auto-height flex parent, which collapsed to 0px and
  rendered an empty pane. Fixed: the `.tldraw-host` now uses
  `position: absolute; inset: 0` so it fills the document pane directly, out of
  the flex chain (the id+class selector beats the base `#document` rule).
- **Validation crash on save/reopen** — loading a saved `.tldr` via the
  `snapshot` prop validates each shape record strictly on insertion and rejects
  snapshots whose `props` omit defaulted fields (`scale`, `isLocked`, …), which
  `getSnapshot()` strips:
  `At shape(type = geo).props.scale: Expected number, got undefined`.
  Fixed: the viewer now mounts a fresh canvas and loads the saved snapshot via
  `editor.loadSnapshot()` in `onMount` — the editor-level method runs the full
  migration + default-prop pipeline before records reach the store. A `flush()`
  method was added so Ctrl+S force-captures edits inside the debounce window.

## [0.47.0] - 2026-07-29

### Added — TLDraw support

TLDraw (the open-source infinite-canvas whiteboard) is now a first-class document
type alongside Excalidraw. Open/edit/save `.tldr` files, theme-aware, with its
own "New tab format" option. Collaboration is Excalidraw+markdown only this
release (TLDraw's sync engine is incompatible with the app's Yjs transport) —
TLDraw tabs hide the Share button.

**Canvas**

- **TLDraw diagrams** — the TLDraw SDK v5 (`tldraw@^5.2.5`) is lazy-loaded only
  when a TLDraw tab opens (zero cost to the entry chunk otherwise, same strategy
  as Excalidraw). Drawings persist as JSON snapshots in `.tldr` files; the store
  listener + 1s debounce mirrors Excalidraw's auto-save. Theme follows the app
  (light/dark).
- **`.tldr` file type** — registered at the OS level (double-click opens in
  mdpeek), in the Open dialog filter, and in folder-search (excluded from grep
  so JSON scenes don't pollute results). A dedicated board glyph distinguishes
  TLDraw tabs from Excalidraw.

**Editor / workspace**

- **New tab format: TLDraw** — Settings → General → New tab format now offers
  TLDraw alongside Home/Markdown/Plain Text/Excalidraw.

Verified by the full test suite (+7 tests, 845 total). The TLDraw viewer itself
is DOM/React orchestration (smoke-tested, like the Excalidraw viewer); the
pure-logic layer (`isTLDrawPath`, doc flag, serialize/restore, file-type
classification) is unit-tested.

## [0.46.0] - 2026-07-28

### Added — 11 more features

A third feature-batch, again grouped into rendering polish, editor power, and
workspace niceties. Every feature is additive (no existing behavior removed)
and verified by a fresh test suite (+59 tests, 838 total). One planned feature
(scrollspy) turned out to already exist — it was dropped from this batch after
verification.

**Markdown rendering**

- **Abbreviations** — Markdown Extra `*[ABBR]: expansion` reference syntax now
  renders `<abbr title="…">` with a native hover tooltip. Whole-word
  occurrences are wrapped via a string-level pre-pass that skips fenced/inline
  code and link destinations, and longest keys match first so `AB`/`ABC`
  coexist cleanly.
- **Collapsible `???` admonitions** — mkDocs/Material `??? note "Title"`
  (collapsed) and `???+ note "Title"` (open) render as native `<details>`/
  `<summary>` pairs, themed to echo the GFM alert callouts. A sibling to the
  non-collapsible `!!!` syntax; the two don't collide.
- **Task-list progress indicator** — every GFM task list now shows a "n/m"
  counter and a progress bar above it, recomputed on each render. Reads like a
  mini project tracker inline in your notes.
- **Spoilers** — Discord/Reddit `||secret||` syntax renders as a click-to-reveal
  redacted span. Implemented as a string-level pre-pass (marked's inline text
  tokenizer eats `|`, same reason as superscript); the body guard keeps GFM
  table delimiter rows from being mistaken for spoilers.

**Editor**

- **Transpose characters (Ctrl+T)** — classic Unix-editing keybind: swaps the
  two characters around the caret (or the last two when at line end).
- **Join lines (Ctrl+J)** — joins the current line with the next, collapsing
  the next line's leading whitespace to a single space.
- **Convert list type** — new "Convert list → bullets" / "→ numbered" commands
  toggle selected line(s) between `- `/`* `/`+ ` and `1. ` markers, renumbering
  ordered lists sequentially and preserving indentation.
- **Select current line (Ctrl+L)** — first press selects the whole caret line;
  a second press within 1.5s extends the selection one line down.
- **Extract selection to new note** — cuts the selection into a new untitled
  markdown tab and leaves a markdown link to it in place of the selection.
  Great for refactoring long notes into linked sub-notes.

**Workspace**

- **Close other / Close to the right (palette)** — the tab context menu already
  had these; they're now also reachable from the command palette (Close other
  tabs, Close tabs to the right, Close all tabs) for keyboard users.
- **Document insights panel** — the stats side panel gains a "Word insights"
  subsection: top-8 words (stopwords filtered), unique-word count, lexical
  diversity (unique/total), and the longest sentence. Backed by a new tested
  `computeInsights` helper.

## [0.45.0] - 2026-07-28

### Added — 13 more features

A second feature-batch, grouped into rendering polish, editor power, and a few
larger workspace features. Every feature is additive (no existing behavior
removed) and verified by a fresh test suite (+166 tests, 33 files, 779 total).

**Markdown rendering**

- **Subscript / superscript** — Pandoc `H~2~O` and `x^2^` syntax now render as
  `<sub>`/`<sup>`. Subscript uses a marked tokenizer extension; superscript
  runs as a string-level pre-pass (marked's inline text tokenizer otherwise
  eats `^` as a plain char). Skips fenced/inline code, and `^…^` containing
  `$` is left for KaTeX.
- **`!!! note` admonitions** — mkDocs/Material/Obsidian `!!! type` blocks now
  render as the same themed callouts the GFM `> [!NOTE]` alerts use. Recognizes
  the full mkDocs type set (`note`, `tip`, `info`, `warning`, `caution`,
  `danger`, `success`, …); unknown types fall back to the NOTE icon but keep
  their keyword in the title.
- **Image-size syntax** — both GitHub `![alt](src "=200x300")` and Obsidian
  `![alt|300](src)` now emit `width`/`height` attributes, with the size token
  stripped from the displayed alt/title.
- **Copy as plain text + Export to .txt** — copies/exports the
  markdown-stripped plain text (no syntax symbols). The stripping regex
  pipeline was factored out of `wordCount` into a shared, tested
  `stripMarkdown` helper.

**Editor**

- **Reopen closed tab (Ctrl+Alt+T)** — a stack of recently-closed tabs (capped
  at 20, deduped by path) lets you undo an accidental close, just like every
  browser/editor.
- **Table formatter + sort-by-column** — new "Format table" command aligns
  pipes and pads cells (preserving `:--:` alignment markers); "Sort table
  rows ↑/↓" sorts body rows by a chosen column (numeric-aware, keeps the
  header + delimiter rows in place).
- **Smart paste** — pasting a URL over a selection now makes a markdown link;
  pasting rich HTML (a copied table, list, or styled text) converts it to
  markdown. Default-on; toggle in Settings → Editor. Image paste still wins
  when an image is on the clipboard.
- **Heading-link autocomplete** — typing `](#` or `[[#` suggests the current
  doc's heading slugs (matched against both slug and display text).
- **Image gallery navigation** — the click-to-zoom lightbox now has ‹ › arrow
  buttons + arrow-key navigation across every image in the doc, with an
  `i / n` counter pill.

**Workspace**

- **Local version history** — every save now writes a timestamped snapshot to
  `%LOCALAPPDATA%\mdpeek\versions\`, pruned to the 25 newest per file. The new
  "Restore version…" command lists snapshots (relative time + size) and opens
  one in a fresh tab — the live file is never auto-overwritten.
- **Tag pane** — a side panel listing every `#tag` across the open folder
  (reuses the existing tag-gathering cache). Click a chip to pre-seed
  folder-search with `#tag`.
- **Side-by-side reference pane** — open a second doc rendered read-only
  beside the active editor ("Open doc beside"). Read-only by design: a fully
  editable second pane would need a CodeMirror swap. The pane re-renders when
  its source doc changes and clears if that doc is closed.
- **Document statistics panel** — a togglable panel with paragraphs, sentences,
  average sentence length, long-word count, and estimated reading + speaking
  time, alongside the existing word/char counts.

### Fixed

- **Latent image-renderer crash** — the `image()` renderer called an undefined
  `escapeAttr` helper, which threw on every image with an alt or title. Now
  uses the shared `escapeHtml` (correct for attribute values); the local
  text-only escaper was renamed `escapeText` to disambiguate.

## [0.44.0] - 2026-07-28

### Added — Everything from the audit (11 features)

A batch of 11 small-but-missing features, each plugging a gap identified in the
v0.44 audit. All pure-frontend except one tiny Rust helper. No existing behavior
changed; every feature is additive.

#### Editor

- **Table cell navigation.** Pressing Tab / Shift+Tab *inside* a markdown table
  row now jumps cell-to-cell (and wraps to the next/previous row at the edges)
  instead of inserting indent. Outside a table, Tab still indents as before.
- **Editor outline pane.** A collapsible panel showing the active doc's
  headings, floating top-right of the editor. Click a heading to jump the caret
  there. Toggle via the command palette ("Toggle editor outline"). Edit-mode
  only — view mode already has the sidebar TOC.

#### Writing aids

- **Writing goal.** Set a word-count target ("Set writing goal…" in the
  palette); the status bar shows a live `🎯 written / goal (pct%)` chip that
  turns green when you hit the target. Progress measures *new* words written
  since the goal was set, not the doc total.

#### Markdown rendering

- **Auto-TOC marker.** A standalone `[[toc]]` line in a doc expands to an
  inline, clickable list of the document's headings — anchor links resolve to
  the same slugs the renderer generates. Markers inside code fences are left
  alone, and slug collisions are deduped to match.
- **Definition lists.** `Term` followed by one or more `: Definition` lines
  now renders as a proper `<dl><dt><dd>` block, with inline markdown (bold,
  links, …) supported in both the term and the definitions.

#### Export & external

- **Copy as HTML source.** Copies the rendered HTML *source* (not rich text)
  to the clipboard — for pasting into a CMS, email source view, or code editor.
- **Open in browser.** Stages the rendered doc as a temp HTML file and hands
  it to the system default browser. No save dialog.

#### Workspace & file management

- **Document templates.** Save the current doc as a reusable template
  ("Save as template"), then create new docs seeded from it ("New from
  template…"). Templates persist in localStorage and survive restarts.
- **Link checker.** "Check links" scans the active doc for `[[wiki]]` and
  `[text](file.md)` links, compares each target against the files actually in
  the doc's folder, and lists any that don't resolve. Click a broken link to
  jump to its line.

#### Themes & appearance

- **Theme scheduling.** A "Theme mode" segmented control in Appearance lets
  the app follow the OS theme (Match system) or switch by time of day
  (dark 19:00–07:00, light otherwise). Manual is the default; picking a theme
  card flips back to manual.
- **Per-document theme override.** Pin a theme to one doc ("Pin theme to this
  doc" in the more menu) so it always renders in that palette regardless of
  the global theme. Switching away restores the global automatically.

### Changed

- `applyThemeImpl` split into a visual-only `applyThemeVisuals` (used by the
  per-doc override so it doesn't overwrite the global preference) + the
  persisting wrapper.
- New `write_temp_html` Rust command stages rendered HTML in the OS temp dir
  for the "Open in browser" feature.

### Tests

672 pass (+69): table cell nav (8), expandTocMarker (5), definition lists (4),
writing-goal (9), link-checker (13), templates (10), theme-schedule (8),
doc-theme (12).

## [0.43.0] - 2026-07-28

### Fixed — Terminal freeze on close

The integrated terminal could put the window into a "Not Responding" state
when the app was quit while a terminal was open. Two reinforcing root causes,
both fixed:

- **`destroyAll()` no longer respawns a PTY during shutdown.** Closing the
  last terminal tab normally recreates a fresh one so the drawer is never
  empty — but during app shutdown that branch fired a brand-new
  `spawn_terminal` milliseconds before `app.exit(0)`, racing process teardown
  and hanging the window. The teardown path now skips the respawn.
- **`kill_terminal` no longer holds the state mutex across `child.kill()`.**
  On Windows ConPTY, `TerminateProcess` can stall briefly (interactive
  PowerShell, antivirus, profile unload); while it stalled, every other
  terminal IPC queued behind the same lock and the whole app looked frozen.
  The kill now runs on a worker thread, off the IPC thread.
- New `kill_all_terminals` command drains every live PTY in one shot on
  shutdown so `TermState` is empty by the time `quit_app` drops it.

### Changed — Terminal now matches every theme

The terminal's ANSI colors and chrome were hardcoded and only looked right on
the default dark theme. Now:

- **ANSI palette is derived from theme tokens.** Green follows `--success`,
  yellow `--alert-warning`, cyan `--alert-note`, magenta `--alert-important`,
  red `--danger`, blue `--accent` — so Dracula gets its signature greens,
  Solarized its yellows, Nord its frosts, instead of generic Tailwind colors.
- **Theme-aware drawer shadow** via `color-mix(in srgb, var(--fg) 12%, …)`
  replaces the hardcoded `rgba(0,0,0,0.25)` that was harsh on light themes
  and invisible on dark ones.
- **Active tab gets an accent underline**, and the close button turns into a
  proper red disc on hover (the old white tint was invisible on light themes).
- **Resize handle** now shows a thin always-visible grab bar that brightens
  to the accent on hover, instead of flooding the whole 8px strip.
- Dropped a no-op `backdrop-filter: blur(12px)` (the drawer bg is opaque, so
  it cost performance in WebView2 and rendered nothing).

## [0.42.0] - 2026-07-27

### Added — Polish batch

Many small completions across the editor, settings, and docs. No architectural
changes; every feature is a pure addition.

**Editor**

- **Sort lines** — command palette: "Sort lines A→Z" / "Sort lines Z→A".
  Sorts the selected range, or the whole document if the selection is a caret.
  Case-insensitive (locale-aware). No keybind (palette is the discovery
  surface, matching `goto-line`/`backlinks`).
- **Five new toolbar buttons**: H3 heading, task-list item (`- [ ]`), insert
  table (3×3 skeleton), horizontal rule (`---`), and image placeholder. The
  toolbar previously stopped at H2 and had no table/hr/image affordance.

**Settings**

- **Export / Import settings** — two new buttons in the settings header (next
  to Reset). Export downloads a JSON snapshot of every `mdpeek-*` preference;
  Import reads one back and re-applies all live state. Only keys in the
  canonical `SETTING_KEYS` list are touched (no arbitrary localStorage
  injection); values are type-checked to strings.

**Docs**

- **Shortcuts table rebuilt.** Added missing global shortcuts
  (`Ctrl+Shift+R` reading mode, `Ctrl+,` settings, `Ctrl+Shift+K` kanban,
  `Ctrl+`` terminal) and two new sections — **Reading mode** (width / font /
  theme / font-family / outline / exit) and **Presentation mode** (nav /
  fullscreen / notes / style / exit). Speaker-notes `N` (added in v0.40) and
  reader outline `O` (v0.41) are now documented.

### Tests & internals

- New pure function `sortLines` in `editor-logic.js` (locale-aware, preserves
  surrounding text, no-op for <2 lines).
- **+8 tests** (sortLines: asc/desc/multi-line/case-insensitive/no-op/
  preserve-outside/trailing-newline/caret-position). **602 total.**

## [0.41.0] - 2026-07-27

### Added — Productivity batch

Four daily-use wins. All logic stays in unit-tested pure modules; no new
dependencies, no Rust changes.

**Editor / Autocomplete**

- **Trigger-char autocomplete** for emoji, wiki-links, and tags. Type `:smil`
  in the editor → a dropdown of matching emoji shortcodes appears; Tab or
  Enter accepts. `[[read` suggests `.md` files in the current folder;
  `#pro` suggests tags already used across your notes. Arrow keys navigate,
  Esc dismisses. The dropdown is non-focusable and positioned at the caret
  (mirror-div technique). Gated by a feature flag (on by default).

**Find / Replace**

- **Regex + whole-word find.** Two new toggles in the find bar (next to the
  existing `Aa` case button): `.*` for regex, `W` for whole-word. Regex
  accepts standard JS patterns (`cat|dog`, `h\w+`); invalid patterns show
  "no match" instead of throwing. Whole-word is auto-disabled while regex is
  on (a regex expresses its own boundaries). Single-doc only — folder search
  keeps its substring behaviour.

**Reading / Navigation**

- **Reader outline (TOC).** Press `O` in Reading Mode to toggle a sidebar
  listing every heading (h1–h6). Click an entry to jump to it. State
  persists across sessions via `mdpeek-reader-toc`. Also fixes a latent gap
  in the view-mode TOC (which only showed h1–h3) for the reader surface.

**Settings / Power users**

- **Custom CSS injection.** Settings → Appearance → *Custom CSS* — a
  textarea where you can paste styles scoped to `.markdown-body`. Applies
  live (debounced) to every rendered surface: view article, edit preview,
  reader, slideshow. Stored in localStorage; included in the reset action.

### Tests & internals

- New pure module `src/lib/autocomplete.js` (`detectTrigger`,
  `buildCandidates`, `acceptSuggestion`) + `src/views/autocomplete-dropdown.js`
  (caret-positioned overlay).
- `findMatches` extended with `{ regex, wholeWord }` options object;
  backward-compatible (legacy 3-arg positional form still works).
- `EMOJI_MAP` exported from `emoji.js` for the autocomplete source.
- **+33 tests** (autocomplete 25, findMatches regex/whole-word 8). **594 total.**

## [0.40.0] - 2026-07-27

### Added — Portable images, backlinks, speaker notes, wiki auto-create

Four features focused on note-taking workflows. Three are pure additions;
one (paste-image default) flips to a portable default that you can revert.

**Editor / Images**

- **Pasted images save beside the doc with a portable relative link.** When
  you paste or drop an image into a saved `.md` file, it now writes to
  `<docDir>/assets/<hash>.<ext>` and inserts `![](assets/<hash>.<ext>)` — so
  moving, copying, or sharing the doc keeps the image working. The previous
  behaviour (global assets folder + absolute `file://` URL) is preserved as a
  fallback for untitled docs and is available as an opt-out under
  Settings → Editor → *Save pasted images beside the doc* (on by default).

**Navigation / Backlinks**

- **Find backlinks** command (palette: "Find backlinks"). Scans the open
  folder for both `[[Wiki]]` and `[text](file.md)` links pointing at the
  active doc and lists the linking files in a quick-switcher, with the
  matching line as a preview hint. Selecting one opens it. Reuses the
  Rust-side `search_in_folder` grep — two parallel queries, no new IPC.

**Presentation / Speaker notes**

- **Speaker notes in slideshow mode.** Lines starting with `note:` and
  `<!-- note: … -->` HTML comments are stripped from the visible slide and
  surfaced in a toggleable bottom panel (press `N` during a presentation).
  Both syntaxes are case-insensitive; the `note:` form is line-anchored so
  prose mentioning "note:" mid-sentence stays on the slide.

**Links / Wiki auto-create**

- **Click a missing `.md` link to create it.** Clicking a `[[DoesNotExist]]`
  wiki-link (or `[text](missing.md)`) that doesn't resolve shows a clickable
  toast *"<file> not found — click to create"*. One deliberate click writes a
  small H1 starter, opens the new doc, and refreshes the file tree. The
  second click is intentional — typos never silently write junk files.

### Tests & internals

- New pure modules: `src/lib/backlinks.js` (`docBasename`, `backlinkQueries`,
  `formatBacklinkItems`), `src/lib/slides.js` (`extractSpeakerNotes`),
  `buildRelativeImageMarkdown` added to `editor-logic.js`.
- `makePicker` gained a `setItems` method so pickers can populate lazily
  (used by the backlinks picker).
- **+35 tests** (backlinks 18, slides 14, image-markdown 3). **561 total.**

## [0.39.0] - 2026-07-27

### Added — Project-wide find & replace

Replace text across every file in the open folder, straight from the folder
search panel. The matching engine is a pure, unit-tested module so the live
preview and the actual replacement can never diverge.

- **Replace bar in the folder-search panel.** After running a search, type a
  replacement, see a live per-file diff preview, then apply across all files
  or a selected subset.
- **Pure substitution engine** (`src/lib/replace.js`): `findAllMatches` +
  `applyReplacements`, code-point-based offsets (emoji-safe), case-sensitive
  toggle, non-overlapping left-to-right matching. 20 unit tests.
- **Batch file I/O** (Rust): `read_files_batch` and `write_files_batch`
  commands with per-file error isolation — one unreadable or unwritable file
  never aborts the batch. Reuses the binary-skip + lossy-UTF-8 path from
  `search_in_folder` so replace operates on the exact same file set search did.
- **Safe write semantics:** files open in a tab with unsaved edits are never
  clobbered; clean open tabs are synced in place after a write so the editor
  reflects the change without a watcher round-trip.

## [0.38.0] - 2026-07-27

### Added — Highlight syntax, reader fonts, jump to heading

Three features. No new dependencies; all logic stays in unit-tested pure
modules (`highlight.js`, `reading.js`, `editor-logic.js`).

**Editor / Preview**

- **Highlight marker `==text==`.** Pandoc/Obsidian convention, now rendered as
  a themed `<mark>` (yellow tint that adapts to dark themes). Toolbar button
  next to Strikethrough + `Ctrl+Shift+H`. Implemented as a marked tokenizer
  extension so it can't be confused with `===` heading underlines or `==`
  inside code spans — the parser only recognizes it as inline prose syntax.

**Reading Mode**

- **Font family cycle.** `F` (or the new "Aa" button in the reader bar) cycles
  sans → serif → mono. Sans inherits the global app font; serif and mono use
  curated stacks. Persists independently of the other reader prefs.

**Navigation**

- **Go to heading (command palette).** A new "Go to heading…" entry in the
  `Ctrl+Shift+P` palette lists every `#`-`######` heading in the active doc
  (indented by level); selecting one scrolls the caret there. Edit-mode only
  (view mode already has the sidebar TOC). Reuses the same `scrollEditorToLine`
  helper as Go to line.

## [0.37.0] - 2026-07-27

### Added — Editor completeness + navigation

Seven features closing the remaining obvious editor gaps, plus a Go to line
command. No new dependencies; all logic stays in the unit-tested
`editor-logic` module.

**Editor**

- **Strikethrough button + `Ctrl+Shift+X`.** A formatting toolbar button (next
  to Italic) and a matching keyboard shortcut for `~~strikethrough~~`. The
  renderer already supported it; only the UI was missing.
- **Blockquote shortcut `Ctrl+Shift+.`.** The Quote toolbar button now has a
  keybind, matching Bold / Italic / Code.
- **`Tab size` setting (2 / 4 / 8 spaces).** The editor no longer hardcodes
  2-space indent — pick 2, 4, or 8 in Settings → Editor. Tab and Shift+Tab
  respect it; the textarea's `tab-size` CSS follows along.
- **`Word wrap` setting.** Soft-wrap was always on; now toggle it off in
  Settings → Editor for horizontal scrolling on wide tables/code. Default on
  (unchanged behavior).
- **`Spellcheck` setting.** The editor was hardcoded `spellcheck="false"`;
  writers can now turn squiggles on in Settings → Editor. Default off
  (unchanged behavior).
- **Go to line (`Ctrl+G`).** Prompts for a line number and scrolls the caret
  there, matching VS Code / Sublime. Also in the command palette.
  **Note:** `Ctrl+G` was previously "find next" — it's been reassigned. Find
  next/prev are still on `F3` / `Shift+F3` and `Enter` in the find bar, so
  nothing is lost.

**Reading Mode**

- **Scroll position memory.** Exiting and re-entering Reading Mode on the same
  document now resumes where you left off, instead of jumping to the top.

**Command palette**

- **Insert today's date.** New palette entry inserts `YYYY-MM-DD (locale date)`
  at the caret — handy for journals and meeting notes.

## [0.36.0] - 2026-07-26

### Added — Eight quality-of-life features

A batch of small, independently-useful improvements spanning the editor, the
preview, Reading Mode, and the window. No new third-party dependencies; the
emoji set is a curated inline table (~180 shortcodes, ~6 KB) instead of a full
emoji dataset.

**Editor**

- **`Ctrl+D` — duplicate line(s).** Duplicates the current line (or each line
  in the selection) downward, selection on the copy so a second `Ctrl+D`
  duplicates again. Matches VS Code / Sublime muscle memory.
- **`Alt+↑` / `Alt+↓` — move line(s) up / down.** Swaps the caret's line (or
  the selected block) with its neighbor. No-op at the doc's edges.
- **`Ctrl+/` — toggle HTML comment.** Wraps the selection (or the caret's
  line) in `<!-- -->`; running it again unwraps. Markdown has no native line
  comment, so this is the canonical way to hide prose.

**Preview**

- **Click-to-zoom images.** Clicking any inline image in the rendered markdown
  opens it full-size against a dimmed backdrop; click anywhere or press `Esc`
  to close. Images inside links still navigate normally.
- **Lazy-loaded images.** Images now carry `loading="lazy" decoding="async"`,
  so long image-heavy documents scroll smoothly instead of decoding every
  image upfront.
- **Emoji shortcodes.** `:smile:`, `:thumbsup:`, `:tada:`, `:heart:` and ~175
  more render as emoji in prose. Shortcodes inside code spans and fenced code
  blocks are left untouched, and the regex avoids matching URLs, times
  (`12:30`), and the existing `::flashcard::` syntax.

**Reading Mode**

- **Scroll progress bar.** A thin accent strip under the control bar fills as
  you read, mirroring the slideshow's progress indicator. Respects
  reduced-motion.

**Window**

- **Always-on-top (pin).** A pin button in the titlebar (and `Ctrl+Shift+A`)
  keeps the window floating above other apps — handy for taking notes
  alongside a browser or PDF. The button is hidden in browser dev (where the
  Tauri API isn't available).

## [0.35.1] - 2026-07-26

### Fixed — Reading Mode "Fill" width option

Reading Mode capped the article at 880px even on wide monitors, wasting screen
space. Added a fourth width stop — **Fill** — that removes the max-width cap
entirely so the article stretches to the viewport.

- Cycle the width with `[` / `]` (or the width buttons in the reader bar):
  `narrow (580) → medium (720) → wide (880) → fill (full width) → narrow…`
- Fill keeps generous side padding (`max(32px, 8vw)`) so text stays off the
  screen edges and breathes on ultrawide monitors.
- The three fixed stops remain for readers who prefer a constrained column.

## [0.35.0] - 2026-07-26

### Added — Editor & preview behave the way you'd expect

Three small features closing the most jarring "why doesn't this work?" gaps
between mdpeek and a real editor. No new dependencies; all logic is in the
pure, unit-tested `editor-logic` module.

- **Click task-list checkboxes in the preview.** A `- [ ]` checkbox in the
  rendered view is now clickable — clicking it flips the source markdown to
  `- [x]` and re-renders instantly. Works on saved files (auto-saves silently)
  and unsaved/untitled docs (marks dirty). The checkbox cursor is a pointer and
  hover highlights the accent border, so the affordance is discoverable.
  Keyboard-accessible (`role=checkbox` + `tabindex`). Fenced code blocks
  containing `- [ ]` are skipped so they don't get mistaken for tasks.
- **`Ctrl+K` (or `Cmd+K`) inserts a Markdown link.** Wraps the selection as
  `[selection](url)` and places the caret in the URL slot. If a URL is on the
  clipboard, it's pre-filled automatically (best-effort; falls back gracefully
  if clipboard read is blocked). Mirrors VS Code / Typora.
- **Cursor position in the editor status bar.** The status bar (already showing
  word count, char count, selection count, reading time) now also shows
  `Ln 12, Col 8`, updating live as the caret moves.

## [0.34.1] - 2026-07-26

### Fixed — Settings & Slideshow polish

Three UI bugs that made parts of the app look broken or unfinished.

- **Appearance: theme grid collapsed to one column.** A CSS source-order bug
  let the base `.setting-row { align-items: center }` rule override the theme
  grid's `align-items: stretch`, shrinking the grid to its intrinsic width and
  stacking all 10 theme cards vertically into a single 135px column. The panel
  ballooned to ~1460px tall. Fixed by bumping `.setting-row-block` specificity
  to `.setting-row.setting-row-block` so it wins regardless of source order.
  The grid now lays out 4-wide as intended.
- **About: stale version + inconsistent layout.** The "Version" label was
  hardcoded to `0.32.2` in the HTML and never updated by JS, so it lagged
  behind every release. The Updates panel's "Current version" only resolved
  via the Tauri runtime API and showed `v—` in any non-Tauri context. Both
  now read from a build-time `__APP_VERSION__` constant (injected by Vite
  `define` from `package.json`), with the runtime value still overwriting
  when available. The About card also now spans the full panel width to
  match the Updates card below it (was a narrow 360px island).
- **Slideshow: deck ignored your theme + style toggle was invisible.** Deck
  style hardcoded a dark `#1a1a1a` backdrop, flash-banging light-theme users
  the moment they presented. It now follows the app theme via `--bg`/`--fg`
  tokens. The deck↔reading switch was keyboard-only (`S`); there's now a
  visible style-toggle button (top-right) with a label showing the target
  mode. A slim accent progress bar was added across the top, and the counter
  pill + hint were strengthened for legibility.

## [0.34.0] - 2026-07-25

### Added — Reading Mode + rendering polish

A focused release on the reading experience. Most "rendering power-ups"
(Mermaid diagrams, KaTeX math, HTML/PDF export, code copy buttons) already
shipped in earlier versions — this closes the genuine gaps: a true immersive
reader, opt-in code-block line numbers, language badges, and offline-bundled
rendering CSS.

- **Immersive Reading Mode** — a Safari-Reader / Pocket-style full-screen
  overlay (`Ctrl+Shift+R` or the toolbar). Adjustable column width
  (`[` / `]`), text size (`+` / `-`), and color theme (`T` — light / sepia /
  dark, independent of the app theme). Shows word count + reading-time
  estimate. Reuses the live renderer so Mermaid diagrams, KaTeX math, syntax
  highlighting, footnotes, and GFM alerts all render exactly as on screen.
  Distinct from Focus mode (F11, which only hides chrome) — Reading Mode is
  a real overlay with its own typography + color presets.
- **Code-block line numbers** — opt-in setting (Editor → "Code block line
  numbers") adds a 1-indexed gutter to fenced code blocks in rendered
  Markdown. Mirrors the code-file viewer's gutter. Off by default (noisy on
  short blocks).
- **Language badges** — each fenced code block now shows a small language
  pill (top-left, on hover) so you can tell at a glance what you're reading.
- **Offline-bundled KaTeX + highlight.js CSS** — KaTeX math CSS and all six
  highlight.js themes are now bundled locally from the npm deps instead of
  loaded from a CDN. **Math styling and code colors no longer break when
  offline**, and the KaTeX CSS version skew (CDN pinned to 0.16.11 while the
  runtime was 0.17.0) is fixed.

### Tests
- Added `test/reading.test.js` (22 tests): option cycles, reading-time
  estimate, preference loading with fallbacks. Extended `test/renderer.test.js`
  (+9 tests): language badge presence/skip/idempotency, gutter opt-in default,
  row count, phantom-line trim, copy-button coexistence. Full suite:
  **405 passing**.

## [0.33.0] - 2026-07-25

### Added — Workspace hub: Board · Calendar · Tasks · Review (+ Pomodoro)

The Kanban board is now a unified **Workspace** with four tabs sharing one
toolbar. Open it the same way as before (Kanban button / Ctrl+Shift+K /
command palette) — it lands on Board by default and remembers the last tab.

- **Pomodoro timer** — a header pill (mirrors the collab-status pill) shows a
  live countdown across the whole app. 25/5/15 phases, long break every 4,
  persists across restarts (never auto-resumes running — you tap ▶ to resume).
  The single `setInterval` is cleared on quit. Started via the pill, the
  palette ("Start Pomodoro"), or the Board.
- **Calendar** — a month grid of your daily notes (`YYYY-MM-DD.md` in your
  notes folder). Days with notes get an accent dot + word count; click a day
  to open or create that note. Prev/next/Today navigation; remembers the last
  viewed month.
- **Tasks inbox** — a unified list merging your Kanban cards (todo/doing)
  with `- [ ]` / `- [x]` checkboxes scanned from every note in your folder
  (via the existing `search_in_folder` Rust command, filtered to real GFM
  task syntax). Sort by newest/source/due/status; filter via the shared
  search box; click a note-task to jump to its source; toggle its checkbox
  to write `- [x]` back to the file.
- **Review (spaced repetition)** — an SM-2 flashcard queue. Scans your notes
  for three card syntaxes (auto-detected): single-line `Q :: A`, callout
  `> [!qa] Q / > A`, and question-like headings + next paragraph. One card
  at a time with a 3D flip reveal; rate Again/Hard/Good/Easy to schedule.
  Scheduling state persists per-card (`mdpeek-srs-cards`); card text is
  re-parsed from notes each session.
- **4 new feature flags** in Settings → Features (Pomodoro / Calendar / Tasks
  / Review); turning one off hides its tab.
- **4 new command-palette entries** (Open Calendar / Tasks / Review / Start
  Pomodoro).

### Architecture

- **5 new pure, unit-tested modules** under `src/lib/`: `dates.js` (calendar
  grid + stamp math), `srs.js` (SM-2 algorithm), `flashcards.js` (3-syntax
  parser), `pomodoro.js` (timer state machine), `tasks.js` (kanban+note
  merger). All DOM-free, fully tested.
- **No new dependencies** (no dayjs, no Anki lib — all hand-rolled). No Rust
  changes (reuses `search_in_folder` + `list_dir` + `read_file` + `save_file`).
- Kanban task shape extended with optional fields (`dueDate`, `pomoCount`,
  `source`) — backward compatible; old data loads fine.

### Fixed

- Removed two duplicate function declarations (`basename`, `escapeHtml`) in
  `main.js` that were SyntaxErrors preventing the module from loading in the
  browser dev environment.

### Tests

- Added `test/workspace.test.js` (43 tests): calendar math, SM-2 scheduling,
  flashcard parser (all 3 syntaxes + code-block skipping), Pomodoro state
  machine, task merger/filter/sort. Full suite: **374 passing**.

## [0.32.2] - 2026-07-24

### Fixed & Improved — Settings dialog overhaul
- **Eliminated opening lag**: Fixed 5-7s opening delay by removing heavy GPU compositing blur filters and converting context-menu registry checks to async background tasks.
- **Opaque modal surface**: Made modal non-transparent with a crisp solid elevated background (`var(--bg-elevated)`).
- **Embedded Updates inside About**: Moved Software Updates controls into the About tab and removed the standalone Updates tab.
- **Expanded workspace layout**: Increased modal dimensions (width 860px, height 520px, sidebar 210px) to maximize usable screen area.
- **Top header controls**: Added "Reset to default" button and a Close (✕) icon button on the top-right header; removed bottom "Done" footer bar.
- **Redesigned Appearance page**: Replaced basic theme cards with rich mini app window previews for all 10 themes with hover elevation and active checkmarks.
- **Default Notes Folder**: Auto-initializes daily notes to system `Documents/mdpeek-notes` with easy folder changing.
- **Tab transition animations**: Added smooth `panel-fade-slide` animations when switching categories.

### Changed — Settings modal visual redesign (Calm Glass)

Visual-only refresh of the Settings dialog to match the v0.32.0 aesthetic.
**No behavior changes** — Reset scope, open/close behavior, and category
memory are all unchanged.

- **Frosted glass dialog card**: `.modal-wide` now uses `backdrop-filter:
  blur(40px) saturate(180%)` with a translucent elevated surface (heavier
  blur than the topbar, since the dialog floats above content). Opaque
  `@supports` fallback. Scoped to Settings only — small confirm dialogs keep
  their plain look.
- **Header bar**: the "Settings" title is now 19px with a hairline divider
  separating it from the two-pane shell.
- **Sidebar (macOS System Settings feel)**: wider (180px), active category
  gets a 3px accent bar on its leading edge (the signature macOS sidebar
  accent) plus the filled accent-soft pill. Added `:focus-visible` ring
  (was missing entirely).
- **Content pane**: dropped the harsh `border-left` divider (the frosted card
  + spacing read cleaner without it). Added a **per-panel title** — a small
  muted capitalized label mirroring the active category (`::before` +
  `attr(data-cat)`, CSS-only). Softened `.setting-card` (removed the
  redundant box-shadow; the hairline border alone reads as a cleaner well).
- **Roomier rows**: `.setting-row` padding `11px 14px` → `14px 16px`; gap
  16px → 18px. `.setting-desc` font-size 11.5px → 12px (back above the 12px
  floor; was a half-pixel oddity).
- **Form controls**: `.setting-select` focus is now `:focus-visible` with an
  `accent-soft` ring (was a plain `:focus` border change that fired on mouse
  click). Added `:focus-visible` ring to `.seg-btn` (was missing).
  `.toggle-thumb` shadow swapped to `var(--shadow-sm)` (was hardcoded rgba).
- **Footer**: slightly recessed background so it reads as a distinct action
  bar rather than trailing padding.
- **Panel-switch animation**: switching categories now fades+slides the new
  panel in (`settings-panel-in`, 180ms ease-out) instead of an instant snap —
  matching the motion language everywhere else. Respects reduced-motion.

## [0.32.0] - 2026-07-24

### Changed — "Calm Glass" UI Overhaul (macOS/Linear-inspired)

A full visual modernization: frosted translucent chrome, soft pill tabs with a
traveling active indicator, a unified motion system, and a de-cluttered topbar.
The app no longer "looks like it's from the 2000s."

- **Frosted glass topbar + sidebar**: `backdrop-filter: blur(20px) saturate(180%)`
  with a translucent elevated surface, hairline bottom border, and an opaque
  `@supports` fallback. Content subtly bleeds through the top chrome — the
  signature macOS/Linear look.
- **Topbar redesign**: replaced the dense 16-button wall with a calm layout —
  soft pill tabs on the left, a **command-K search pill** center piece, a
  3-button view group, a **"More" overflow menu** (document/export/tools
  actions grouped), zoom widget, and a single settings gear. Window controls
  refined (right side, Windows convention, softer hover).
- **Soft pill tabs + traveling indicator**: tabs are now rounded-full pills
  with an `--accent-soft` filled active state. The active-tab underline is a
  single bar that slides between tabs (spring easing) instead of per-tab static bars.
- **macOS-style micro-animations (new `motion.css` + `motion.js`)**: a unified
  motion system — four durations (`--dur-1..4`) + three easings
  (`--ease-out/in/spring`). Every overlay now enters AND exits gracefully
  (modals, menus, toasts, find bar) instead of snapping out. Unified tactile
  button presses, hover lifts, ripple-on-press for filled buttons, sidebar
  glide, and full `prefers-reduced-motion` respect.

### Changed — Theme & Update relocated to Settings

- **Theme picker → Settings → Appearance**: replaced the bare `<select>` with a
  **visual theme grid** — 10 live swatch cards, click-to-apply, accent ring +
  check badge on the active theme. The topbar theme button + dropdown are removed.
  `cycleTheme()` remains in the command palette (Ctrl+Shift+P).
- **Updates → Settings → Updates (new panel)**: shows current version, status
  badge, "Check now" + "Download & restart" buttons, and a new **auto-check
  toggle** (gates the startup silent check, default on). The topbar version
  button is removed; a subtle pulse dot on the Settings gear signals a pending update.

### Fixed — Broken themes

- **Solarized Light & GitHub**: were missing all 10 `--alert-*` variables, so
  GFM callouts (`> [!NOTE]`, `> [!TIP]`, `> [!WARNING]`, …) fell back to the
  wrong colors. Now each defines its own alert palette (Solarized accents /
  GitHub's palette).
- **`light` theme symmetrized**: now has a real `:root[data-theme="light"]`
  rule (was only on bare `:root` — asymmetric and fragile).
- **~20 hardcoded colors removed**: `#34c759`, `#22c55e`, `#ef4444`, `#3b82f6`,
  `#f59e0b` (update dot, shared-tab dot, kanban column accents, kanban
  progress bar, kanban checkbox, kanban danger hovers, save-error) now use
  theme tokens. Added a **`--success`** token to all 10 themes + per-theme
  **`--kanban-todo/doing/done`** accents (so Nord kanban looks Nord, not Tailwind).

### Added — Lucide icon system

- **`lucide` dependency**: introduced a real, tree-shaken icon library for
  consistency. New `src/lib/icons.js` registry centralizes every UI icon;
  HTML uses `<span data-icon="…">` placeholders swapped at boot. ~22 icons,
  ~15–25 KB bundle impact (well under the 25 MB budget).

### Tests

- Added `test/v032-ui.test.js` (31 tests): topbar structure, Settings theme
  grid + updates panel, themes.css token fixes, motion.css system, icons.js
  registry + rendering, motion.js helpers. Full suite: **331 passing**.

## [0.31.3] - 2026-07-24

### Fixed — Full UI & Application Layout Restoration

- **Complete App Restoration**: Fully restored the application layout, header toolbar, theme switcher, settings dialogs, welcome screen, and styling from the verified stable state (`40c8878`), eliminating all render crashes and restoring 100% functionality.

## [0.31.2] - 2026-07-24

### Fixed — Restored Missing Toolbar Action Buttons & Prevented Blank Window Render Failure

- **Restored Complete Header Toolbar (`index.html`)**: Rebuilt all required tool buttons (`btn-open`, `btn-save`, `btn-mode`, `btn-draw`, `btn-sidebar`, `btn-explorer`, `btn-export`, `btn-export-pdf`, `btn-present`, `btn-share`, `btn-daily`, `btn-kanban`, `btn-terminal`, `btn-zoom-in`, `btn-zoom-out`), restoring full feature accessibility.
- **Defensive DOM Binding Safeguards (`main.js`)**: Added safe optional chaining (`el.save?.classList`, `syncToolbarForDoc`) to prevent `TypeError` exceptions from crashing `renderActive()`, ensuring the welcome screen and active documents render reliably on launch.

## [0.31.1] - 2026-07-24

### Fixed — Post-Installation Startup & Tray Icon Rust Panic Safeguards

- **Safe Tray Icon Initialization (`lib.rs`)**: Replaced panicking `.unwrap()` on `default_window_icon()` with safe pattern matching (`if let Some(icon)`), preventing instant startup crashes on cold launch or post-installation NSIS setup runs.
- **PTY Mutex Lock Safety (`pty.rs`)**: Replaced direct `.unwrap()` locks on terminal PTY state with `.unwrap_or_else(|e| e.into_inner())` to prevent thread panics from corrupting app state.
- **Promise Rejection Safeguards (`main.js`)**: Added `.catch()` error bounds to `getVersion()` and session initialization promises to ensure corrupted local state or IPC latency never causes a blank window.

## [0.31.0] - 2026-07-24

### Added & Changed — Rich Micro-Motion Engine & Responsive Theme UI Polish

- **Spring-Physics Micro-Motion Engine**: Integrated tactile spring animations (`cubic-bezier(0.16, 1, 0.3, 1)`) across all tabs, buttons, modals, and interactive controls, introducing responsive hover lifts (`translateY(-1.5px)`), active press scales (`scale(0.95)`), and animated tab appearance keyframes.
- **Glowing Accent Tab Indicators**: Enhanced active tabs with floating card depth (`shadow-md`), animated gradient glow lines (`linear-gradient`), and rotating micro-close (`×`) button transitions.
- **Universal Theme Fidelity**: Validated and polished solid elevated surfaces, glow accents, and WCAG AA contrast across all 8 themes (**Light, Dark, Solarized Light, Solarized Dark, Nord, Dracula, Tokyo Night, Catppuccin**).

## [0.30.0] - 2026-07-24

### Added & Changed — macOS Glassmorphism UI & Out-of-the-Box Penrose Branding

- **macOS Translucent Glassmorphism (`backdrop-filter`)**: Upgraded the app header, command palette, modal overlays, popovers, and sidebars with authentic macOS translucency (`backdrop-filter: blur(24px) saturate(190%)`), hairline glass borders, and popover shadow depth (`--shadow-popover`).
- **Apple Fluid Motion Curves**: Replaced legacy transition timing with native Apple spring easing curves (`cubic-bezier(0.16, 1, 0.3, 1)`), providing instant response and smooth deceleration on tabs, buttons, modals, and dropdown menus.
- **Floating Pill Tab Bar**: Refined the header tab bar with floating glass pill tabs, subtle active shadows, and tactile micro-scale active click states (`transform: scale(0.97)`).
- **Out-of-the-Box Penrose Origami Logo**: Replaced generic AI-style app icons with a bespoke, handcrafted Penrose Isometric Ribbon monogram (`M` + `P`) vector logo across all desktop executable formats (`.ico`, `.icns`, `.png`, StoreLogos).

## [0.29.2] - 2026-07-23

### Changed — Hallmark design overhaul & theme contrast accessibility

- **Hallmark Design System Integration**: Redesigned the Home Screen welcome hub using anti-slop design principles (structural variety, restraint, high-signal typography, and clean 2-column layout with a 310px action sidebar and flexible recent files list).
- **Streamlined Action Cards**: Replaced nested icon containers with unified action cards (`Open File`, `New Note`, `Today's Note`, `Open Folder`) featuring inline Lucide SVG icons and right-aligned `<kbd>` shortcut badges (`Ctrl+O`, `Ctrl+N`, `Ctrl+Shift+E`).
- **Enhanced Theme Contrast & Readability**: Boosted `--fg-muted` text contrast across Solarized Light (`#657b83`), Solarized Dark (`#839496`), Dracula (`#8092c4`), Nord (`#7e8eab`), Tokyo Night (`#747ca8`), and Catppuccin (`#7f849c`) to ensure file paths, timestamps, and secondary text meet WCAG AA standards.
- **Header Alignment & Radial Backdrops**: Aligned brand logo (42px, 10px radius), version badge (`v0.29.2`), and tagline while preserving theme-aware radial background glows on the Home View.

## [0.29.0] - 2026-07-23

### Added — Centralized asset storage & icon standardization

- **Central Asset Storage (`%LOCALAPPDATA%\mdpeek\assets\`)**: Pasted or dropped images in Markdown documents and the terminal drawer now save to a central app data directory using SHA-256 content hashes, preventing scattered `assets/` subfolders across project directories.
- **Tauri Asset Protocol Resolution**: Updated the Markdown preview renderer (`src/lib/renderer.js`) to automatically resolve local image paths and `file://` URLs via Tauri's native `convertFileSrc` handler.
- **Standardized Action & Explorer Icons**: Updated Open File buttons to use `file-up` icons and File Explorer toggles to use `folder-open` icons across the top toolbar, welcome screen, and file-tree sidebar.

## [0.28.3] - 2026-07-23

### Fixed
- **Welcome screen overflow when expanding terminal drawer**: Resolved card content spilling outside card boundary when moving the terminal pane upwards or resizing short viewports. Added container scrolling, flex centering, card overflow containment, and responsive height adjustments.
- **Open file icon updated**: Replaced the closed folder SVG icon on the "Open file" toolbar button and welcome action with an open folder icon (`folder-open`).

## [0.28.2] - 2026-07-22

### Fixed — the editor no longer forces horizontal scrolling (soft-wrap + wrap-aware gutter)

The editor was reported as "shit and unusable" the moment you clicked Edit. Root cause: the textarea had `wrap="off"` hardcoded (`src/views/editor.js:32`), so **any long line overflowed horizontally** — a single long sentence overflowed by 1444px and you couldn't see what you typed without scrolling right. `wrap="off"` was set deliberately (commit `9ebf337`) to keep the line-number gutter aligned after removing the old syntax-highlight overlay, because the gutter, active-line marker, and typewriter mode all assumed "1 source line = 1 visual row" via the naive `lineNum × linePx` formula. Soft-wrap broke all three.

**The fix introduces a hidden mirror element** — the industry-standard technique (used by GitHub's comment box, VS Code's simple editors, Stack Exchange) for measuring wrapped-text positions without a real editor framework:

- **Soft-wrap is ON.** The textarea is now `wrap="soft"`, `white-space: pre-wrap`, `overflow-wrap: break-word`, `word-break: break-word`. Long lines wrap at the editor's right edge instead of scrolling.
- **A visibility-hidden `.editor-mirror` div** is appended to `.editor-wrap`. It echoes the textarea's text one `<div>` per source line, with identical font/padding/width. The browser lays it out natively, so `offsetTop`/`offsetHeight` on each mirror line reflect the real wrapped height. No visible rendering — pure measurement.
- **Wrap-aware gutter.** `syncGutter()` now sets each gutter row's height to the corresponding mirror line's `offsetHeight`. A line that wraps to 3 visual rows gets a 3×lineHeight gutter row; the number renders on the first visual row (top-aligned), continuation rows are blank — exactly GitHub's behavior. Verified: gutter heights match mirror heights to the pixel.
- **Wrap-aware active-line marker + typewriter.** Both now read the caret line's `offsetTop`/`offsetHeight` from the mirror instead of computing `lineNum × linePx`. Eliminates drift on wrapped lines.
- **Mirror width syncs to `textarea.clientWidth`** on every update and on resize, so wrapping points match even when a scrollbar appears/disappears.

### Fixed — two dead-code bugs in the editor controller

Found during the editor exploration:

- **Snippet picker was broken in edit mode.** `insertSnippetIntoEditor` (main.js:870) called `doc.editor.getSelection()` and `doc.editor.replaceRange(...)` — neither method was ever implemented on the editor controller, so the snippet picker silently no-op'd. Added both methods to the controller: `getSelection()` returns `{start, end}`, `replaceRange(start, end, text)` splices + refreshes. The existing call sites now resolve.
- **Status bar selection word-count was broken in edit mode** (main.js:2911) — same root cause, same fix.

### Tests
- Updated `test/editor-gutter.test.js` to reflect soft-wrap (3 tests adjusted + 1 new test verifying gutter row heights are always set from the mirror). All **300 tests pass** (299 + 1 new).

## [0.28.1] - 2026-07-22

### Changed — active line highlight refinement & app stability

- **Refined Active Line Highlight**: Replaced heavy opaque line background blocks with a subtle transparent accent tint (`--accent-soft`) and a 2px left border indicator next to the gutter. Removed laggy position transition for zero-delay cursor tracking.
- **Active Line Settings Toggle**: Added an "Active Line Highlight" checkbox in Settings → Editor so users can toggle line highlighting ON or OFF anytime.
- **Improved App & PTY Process Cleanup**: Updated `kill_terminal` backend command in Rust (`src-tauri/src/pty.rs`) to explicitly call `_child.kill()` when closing terminal tabs to avoid orphaned subprocesses.
- **Global Exception Guarding**: Added global handlers for unhandled promise rejections and ResizeObserver loop limit warnings to prevent non-fatal error dialogs/console noise.

## [0.28.0] - 2026-07-22

### Changed — modern Kanban Board UI & feature overhaul

- **Visual Refresh:** Redesigned the Kanban board with a modern header toolbar, subtle glassmorphism backdrop, colored column top-borders (`To Do` blue, `In Progress` amber, `Done` emerald), elevated card shadows (`box-shadow`), smooth drag rotation, and hover micro-animations.
- **Completion Progress Bar & Live Task Stats:** Added an interactive header progress bar displaying overall completion percentage alongside live task counts (`N of M done (X%)`).
- **Real-Time Task Filtering:** Integrated a instant search/filter bar in the Kanban header to filter cards across columns.
- **Task Checkboxes & Inline Editing:** Added task completion checkboxes on cards for one-click status toggling and supported double-clicking task text for seamless inline editing.
- **Auto-Parsed Tag Badges & Timestamps:** Automatically parses hashtags (`#bug`, `#feat`, `[High]`) into colorful pill badges and displays formatted relative timestamps (`Just now`, `5m ago`, `2h ago`).
- **Clear Completed Action:** Added a "Clear Done" toolbar button to flush completed tasks in one click.

## [0.27.3] - 2026-07-22

### Fixed — image pasting support & xterm text descender clipping

- **Font Descender Rendering Fix:** Resolved character descender clipping (`g` rendering like `q`, `y` like `v`) by removing raw CSS `var(...)` functions from `xterm.js` Canvas font family initialization and adding `getTerminalFontFamily()` + `lineHeight: 1.25`.
- **Clipboard Image Paste to Terminal:** Added automatic image clipboard handling for `Ctrl+V` and DOM `paste` events. When pasting an image into the terminal (for Claude CLI / LLM tools), the image is saved to disk and its quoted path is inserted directly into the shell input line.

## [0.27.2] - 2026-07-22

### Fixed — integrated terminal input and dimension sync

- **Persistent PTY Stdin Writer:** Fixed a critical issue in `src-tauri/src/pty.rs` where `spawn_terminal` took and dropped the PTY writer as a smoke test, closing the process stdin. `TermEntry` now retains the writer handle persistently so `write_terminal` executes keystrokes correctly.
- **Initial Viewport & Resize Sync:** Synchronized `fit.fit()` layout calculations and attached viewport listeners prior to invoking `resize_terminal` so terminal rows and columns stay aligned with xterm.js right from startup.
- **Clipboard Operations:** Added custom key handlers for `Ctrl+C` (copy active text selection) and `Ctrl+V` (paste clipboard text).

## [0.27.1] - 2026-07-22

### Fixed — terminal "backend did not respond" error

v0.27.0's terminal spawn had a **4-second frontend timeout** that was too aggressive. On machines with PowerShell 7 installed, the cold-launch sequence (probe `pwsh.exe --version` + spawn the ConPTY + PowerShell profile load + first IPC round-trip) regularly exceeded 4s, so the frontend gave up and showed *"Failed to start terminal: terminal backend did not respond"*. The backend was actually working — verified via `eprintln!` logs showing spawn completes in well under a second; the timeout was racing against unrelated IPC/profile overhead.

Two fixes:

- **Frontend timeout raised from 4s → 15s.** PowerShell cold-start with a heavy `$PROFILE` can take several seconds on first launch; 15s gives comfortable headroom while still failing cleanly if the backend is genuinely absent.
- **PowerShell-7 probe made non-blocking.** The `pwsh.exe --version` detection used to run synchronously on the IPC thread via `Command::output()`. If `pwsh.exe` on PATH misbehaved (hung waiting for input, slow profile load), it could block the whole `spawn_terminal` command. Now the probe runs on a worker thread with stdin/stdout/stderr wired to `Stdio::null()` and a hard **1.5s `recv_timeout`** — on any doubt we fall back to the universally-installed `powershell.exe`.
- Added diagnostic `eprintln!` logging at every checkpoint in `spawn_terminal` (openpty, probe result, spawn_command pid, slave drop, master move, take_writer, return id) so future spawn issues are immediately diagnosable in `tauri dev` output.

## [0.27.0] - 2026-07-22

### Changed — the terminal is now a real PTY (VS Code-style)

The integrated terminal was completely rewritten. Previous versions (v0.25.0–v0.26.1) used a **fake, request/response shell**: each Enter spawned a fresh `cmd.exe /C "<cmd>"`, blocked to completion, and dumped all stdout+stderr as plain text into a `<div>`. That broke streaming output (`npm install`), ANSI colors, interactive commands (`node`, `python`), Ctrl+C, persistent `cd`/env/aliases, and the prompt said PowerShell while running cmd.exe.

**v0.27.0 replaces the fake shell with a real pseudo-terminal**, the same architecture VS Code uses:

- **Backend:** the [`portable-pty`](https://crates.io/crates/portable-pty) crate spawns a real **ConPTY** (Windows 10 1809+) running PowerShell. Output streams byte-by-byte over a typed Tauri 2 `Channel`. Keystrokes are written back via `invoke`. Four new commands: `spawn_terminal`, `write_terminal`, `kill_terminal`, `resize_terminal`. Lives in a new `src-tauri/src/pty.rs`.
- **Frontend:** [`@xterm/xterm`](https://github.com/xtermjs/xterm.js) (the exact renderer VS Code's terminal uses) replaces the `<div>` + `<input>` combo. Keystrokes pipe straight to the PTY; PTY bytes pipe straight to xterm.js. ANSI escapes are parsed natively, so colors, cursor movement, and TUI apps all work.
- **Shell:** prefers PowerShell 7 (`pwsh.exe`) when installed, falls back to Windows PowerShell 5.1 (`powershell.exe`). Launched with `-NoLogo`. The old behavior of running `cmd.exe` while labeling the prompt `PS >` is gone.
- **Multi-tab:** preserved. Each tab is one independent PTY + one xterm.js instance. Switching tabs preserves scrollback (the Terminal instance is kept alive; only its mount div is hidden).
- **Drag-and-drop:** preserved. Dropping a file onto the terminal writes its quoted path into the live shell input line (matching real terminal behavior — the path becomes part of the next command).
- **Lifecycle:** closing a tab kills its PTY. Closing the drawer keeps PTYs running in the background (VS Code behavior). Quitting the app kills every live PTY to prevent zombie PowerShell processes.
- **Theme sync:** xterm.js theme is derived from the app's CSS vars (`--bg`, `--fg`, `--accent`, `--danger`, …) and re-applied on every theme switch, so the terminal matches Dracula / Tokyo Night / Light / etc.
- **Resize:** the drawer resize handle + window resize both trigger `fit()` → `onResize` → `resize_terminal`, propagating the new cols/rows to the ConPTY.

### Removed
- `run_shell_command` Rust command and its `CommandOutput` struct (the fake-shell backend). No remaining callers; no tests referenced it.

### Tests
- New `test/terminal.test.js` (7 tests) covering the pure helpers (`readCssVar`, `xtermThemeFromApp`) — the ANSI 16-color palette mapping, fallbacks, and trimming. Establishes the first Tauri IPC mock pattern in the suite (`vi.mock('@tauri-apps/api/core', …)`) for future modules that need to test `invoke`/`Channel` consumers.
- All 299 tests pass (292 existing + 7 new).

### Out of scope (deferred)
- Shell picker UI (PowerShell / cmd / Git Bash dropdown) — PowerShell only for v0.27.0.
- SSH / remote terminals.
- In-terminal search (Ctrl+F) — needs the `@xterm/addon-search` addon.
- Per-tab profile / icon customization.
- Persistent terminal sessions across app restart.

## [0.26.1] - 2026-07-22

### Fixed — Instant Pure-JS `cd` / `cd..` Resolution (Subshell-Free)
- **Instant `cd` Execution:** Removed subshell execution delay for directory navigation commands (`cd`, `cd..`, `cd <dir>`, `cd \path`). `cd` operations now resolve in 0ms synchronously in JS, instant like a native shell prompt.

## [0.26.0] - 2026-07-22

### Added & Fixed — Multi-Tab Terminal & Directory Resolution Fix
- **Multi-Tab Terminal Drawer:** Added multi-tab support (`+` button, tab strip, close tab `✕`) allowing users to open and switch between multiple concurrent terminal sessions with independent working directories and command histories.
- **`cd` & `cd..` Command Resolution:** Rewrote terminal directory navigation handling to support relative paths (`cd ..`, `cd subdir`, `cd /d D:\path`), updating prompt prefix and execution working directory cleanly.
- **Dynamic Layout Shrinking:** Ensured open terminal drawer resizes main workspace area vertically without overlapping document viewer or file tree.

## [0.25.2] - 2026-07-22

### Fixed — File Explorer Chevrons & Layout Push-Down
- **Folder Chevron Direction Fix:** Fixed directory chevron icons in the File Explorer sidebar so right-pointing chevron (`>`) indicates a collapsed folder and down-pointing chevron (`v`) indicates an expanded folder.
- **Non-overlapping Terminal Layout:** Refactored the main workspace layout container into a vertical flex column (`.workspace-container` -> `.workspace-main` + `.terminal-drawer`). Opening the Terminal Drawer now pushes up and resizes the file explorer, viewer, and editor panes cleanly without overlapping.
- **Lightning-Fast Command Execution:** Switched backend command dispatch to `cmd.exe /C` on Windows for instant response times.
- **Base Folder Auto-Sync:** Terminal directory automatically defaults to the open Explorer root directory.

## [0.25.1] - 2026-07-22

### Added — Resizable Layout Blocks & Terminal Drawer Polish
- **Dynamic Terminal Height Resizer:** Added a top drag handle to the Terminal Drawer (`#terminal-resize-handle`) allowing smooth mouse-drag height adjustment between 120px and 80vh.
- **Edit Mode Split Pane Resizer:** Added a middle vertical drag handle (`#pane-resizer`) between the Source Editor and Live Preview panes for customizable split ratios.

## [0.25.0] - 2026-07-22

### Added — Modern Integrated PowerShell Terminal Drawer (`Ctrl+\``)
- **Built-in PowerShell Console:** Toggleable bottom shell panel (`Ctrl+\`` or top bar terminal icon) powered by native Windows PowerShell process execution.
- **Image & File Drag/Drop & Paste Support:** Drag and drop files/photos directly into the terminal or paste screenshots directly from the clipboard (`Ctrl+V`). Images are auto-saved to the active workspace and inserted as quoted file paths into your active CLI prompt.
- **Command History & Directory Auto-Sync:** Navigate past commands with `↑`/`↓`, clear screen with `Ctrl+L`, and automatically sync working directory when switching tabs or using `cd`.

## [0.24.1] - 2026-07-22

### Fixed — Settings Modal Tab Switching Lag
- **Lazy Changelog Rendering:** Resolved modal tab switching lag by rendering the Markdown CHANGELOG on demand when clicking the Changelog tab, rather than eagerly re-parsing it every time Settings opens.

### Added — Settings Feature Flags Category
- **Opt-out Non-essential Features:** Added a dedicated **Features** tab under Settings allowing users to disable/enable non-essential features (*Live Collaboration*, *Kanban Board*, *Presentation Slideshow*, *Markdown Snippets & Templates*, *Daily Notes*).
- **Windows Explorer Right-click Integration:** Preserved and surfaced the *Open with mdpeek* / *Open folder in mdpeek* context menu toggle under Settings → General.

## [0.24.0] - 2026-07-22

### Added — Save Code Block Action Button
- **Direct Code Snippet Download:** Added a "Save code block" button next to "Copy code" on rendered code blocks in view mode. Automatically detects language extensions (`.js`, `.py`, `.ts`, `.json`, `.css`, `.html`, `.sql`, `.sh`, `.rs`, `.cpp`, `.go`) and saves snippet directly to disk.

### Added — Markdown Template & Snippet Picker (`Ctrl+Shift+S`)
- **Quick Snippet Inserter:** Added a dedicated template launcher (`Ctrl+Shift+S`) and command palette action to insert Markdown callout blocks (`[!NOTE]`, `[!TIP]`, `[!WARNING]`), 3x3 tables, task lists, code fences, KaTeX math blocks, and meeting notes templates.

### Added — Selection Word & Character Counter
- **Dynamic Status Bar Selection Counter:** Highlighting text in the editor or view pane now displays `Selected: X w, Y c` alongside total word and character counts in the status bar.

### Fixed — Zoom & UI Polish
- **Document & Editor Zoom:** Fixed CSS `var(--content-font-size)` binding so Zoom In / Out buttons and `Ctrl + Mouse Wheel` scale all rendered Markdown, preview, editor, and PDF views smoothly.
- **Header Alignment & Live Collab Sharing:** Centered the `Live · waiting` collaboration status pill in the top header and restored the Share collaboration icon for code file tabs.

## [0.23.1] - 2026-07-21

### Changed — Live Collaboration Status Pill Polish
- **Compact & Minimalist Pill Design:** Redesigned the top-bar P2P Live Collaboration status indicator (`Live · waiting` / `Live · N peers`) to match the 26px compact height, theme surface variables, and subtle border styling of the top toolbar.
- **Refined Interactivity:** Added active scale transitions and subtle danger highlight on the session end (`×`) button.

## [0.23.0] - 2026-07-21

### Changed — Minimalist Top Bar Redesign
- **Organized toolbar controls into clean, rounded surface groups:** Buttons are now neatly grouped into logical clusters (History Navigation, Document Actions, View/Explorer Toggles, Tools & Productivity, Zoom Control, App Settings).
- **Reduced visual clutter & button sizes:** Scaled toolbar icons and buttons down to a sleek 28px height with 16px icon dimensions and subtle borders, matching native macOS / Windows 11 Fluent editor aesthetics.
- **Retained 100% of features:** All quick actions (Back/Forward, Open/Save, Edit Mode, PDF Annotations, TOC, File Explorer, Folder Search, HTML/PDF Export, Presentation, Share, Daily Notes, Kanban, Zoom, Themes, Settings) remain fully accessible and shortcut-enabled.

### Changed — Redesigned Settings Changelog View
- **Modern Timeline & Card Layout:** Upgraded the Settings Changelog tab with styled version banners, accent category badges (`### Fixed`, `### Changed`, etc.), code block borders, and clean typography.
- **Improved Scannability:** Increased line-height and contrast for release notes so reviewing past updates is effortless.

## [0.22.3] - 2026-07-21

### Fixed — Kanban drag-and-drop actually works in the desktop app
- **Cards couldn't be moved between columns in the desktop (Tauri) build.** v0.22.2 used the HTML5 drag-and-drop API (`draggable="true"`, `dragstart`/`dragover`/`drop`), which works in a plain browser but is silently intercepted by Tauri 2's WebView2 at the OS layer on Windows. The events never reached the DOM, so dropping a card on another column did nothing.
- **Rewrote the drag-and-drop on pointer events** (`pointerdown` / `pointermove` / `pointerup`). Pointer events bypass the OS drag-drop interception entirely and work in every environment (Tauri desktop + plain browser + touch). The lifecycle:
  - `pointerdown` on a card (left button, not on the delete button) records the start position and id.
  - `pointermove` past a 4-pixel slack threshold creates a floating ghost card that follows the cursor and highlights the column under the pointer.
  - `pointerup` drops into the column under the cursor (if any), then tears down the ghost + highlights.
- A plain click on a card (no movement) is now a no-op — the slack threshold prevents accidental drags when the user just wanted to focus the card.
- **Visuals unchanged from v0.22.2:** source card still dims to 40% while dragged, target column still tints with the accent color, ghost is a fresh floating clone with an accent border + shadow.
- Removed the `draggable="true"` attribute from cards (no longer needed). Added `touch-action: none` so pointer events fire reliably on touch devices.

## [0.22.2] - 2026-07-21

### Changed — Kanban is now a full-page view with drag-and-drop
- **The board is now a full-page view** (not a modal). Toggled via `body.kanban-mode`, mirroring the slideshow's `body.presenting` pattern. The view replaces the entire app surface while open — no more cramped modal card, the board gets the full window.
- **Tasks can ONLY be added to the "To do" column.** The In progress + Done columns no longer have add inputs — their footers are gone. The only way to populate them is to **drag cards in from another column**.
- **HTML5 drag-and-drop between columns.** Every card is `draggable="true"`; every column is a drop target. While a card is being dragged over a column, that column tints with the accent color so it's obvious where the drop will land. The card being dragged dims to 40% opacity (the "you're holding this" cue).
- Moved cards land at the bottom of their new column (bumped `createdAt`), so the most-recently-moved card is always last.
- The `Ctrl+Shift+K` shortcut now **toggles** the board (open if closed, close if open). **Esc also closes** the board. No click-outside-to-close because there's no overlay anymore.

### Layout / visual polish
- New toolbar-style header (`.kanban-toolbar`) with the title + a Done button on the right. The Done button has an inline × icon and "Done" label.
- Three-column grid fills the page with 16px gutters + 20px outer padding. Each column scrolls internally, not the board.
- Column header dots moved into a `.kanban-column-header-label` span so the layout is title + dot on the left, count badge on the right.
- Subtle 160ms fade-in animation on open (matches the slideshow).

### Tests
- No new automated tests (drag-and-drop is browser-interaction glue; the underlying `moveKanbanTask` is a 5-line function not worth pinning down in jsdom).
- Existing 292/292 tests pass unchanged.

### Verified end-to-end in the running app
- Full-page layout (view replaces the app surface when open).
- Only the To-Do column has an Add input (In progress + Done have no footer).
- New tasks always land in To-Do regardless of which status the caller passes.
- Dragging a card from To-Do to Done moves it (todo count 3 → 2, done count 1 → 2); the moved card appears in the Done column; localStorage reflects the new status.
- Esc closes; Ctrl+Shift+K toggles open/closed.

## [0.22.1] - 2026-07-21

### Added — global Kanban board
- **A simple three-column task board — To do / In progress / Done — accessible from anywhere in the app via a toolbar button, the command palette, or `Ctrl+Shift+K`.** Tasks live globally (not per-document) in `localStorage` under `mdpeek-kanban-tasks`, so the board is the same across every tab and survives app restarts. No accounts, no sync — just local persistence.
- Each column has its own "Add a task…" input at the bottom; press Enter or click Add to append a card. Cards can be deleted individually via the × button on each card. There is intentionally **no drag-and-drop, no priorities, no due dates** — the board is meant to be "very simple and sorted" as requested.
- The board re-renders from data on every change (cheap; typical usage is <50 tasks), so no per-card event listeners leak across renders. Card text is HTML-escaped on render; user input is capped at 280 chars.
- A colored dot on each column header (gray / amber / green) gives a quick visual cue for the three statuses.

### Conventions followed
- Toolbar button (`#btn-kanban`) added next to the daily-notes button, with the standard `tool-btn icon-only` class + inline feather-style SVG.
- Modal markup mirrors the existing `#share-dialog` pattern (`.modal-overlay.hidden` + `.modal` card). Toggle is via `classList.add/remove('hidden')`, matching every other dialog in the app.
- `Ctrl+Shift+K` shortcut added to the capture-phase keydown handler alongside `Ctrl+Shift+E` (explorer) and `Ctrl+Shift+C` (copy rich).
- Command palette entry: `{ id: 'kanban', label: 'Open Kanban board', hint: 'Ctrl+Shift+K', keywords: 'kanban board tasks todo done progress' }`.
- The `mdpeek-kanban-tasks` key is intentionally **NOT** in the `SETTING_KEYS` array — resetting all settings from the Settings panel should not wipe user tasks.

### Tests
- No new automated tests (the Kanban is pure DOM glue; the persistence layer is one-line `localStorage` wrappers and the rendering is a single template string — no logic worth pinning down in jsdom).
- Existing 292/292 tests pass unchanged.

## [0.22.0] - 2026-07-21

### Added — live collaboration on plain text, code files, and Excalidraw canvases
- **`.txt` (plain text) files can now be shared.** The Share button was previously hidden for plain-text docs; the gate (`doc.plain`) is removed. Host shares a `.txt` exactly like a markdown file — Yjs text CRDT, same Trystero transport, same Share modal. Receivers join into a plain-text tab (no markdown preview pane) that matches the host's UX.
- **Excalidraw (`.excalidraw`) files can now be shared.** Full canvas collaboration: draw on one machine, see it appear on the other in real time. New `collab.startSessionExcalidraw` + `collab.bindExcalidraw` entry points in `src/collab.js` bind a `Y.Map<elementId, Y.Map<field, value>>` to the canvas via Excalidraw's imperative `updateScene` API. Each Excalidraw element becomes a Yjs map entry keyed by its stable string id; remote updates reassemble the elements array and push to the canvas. The bidirectional echo loop (canvas → Yjs → canvas) is broken by a `suppress` flag around inbound `updateScene` calls plus the `'self'` transaction origin on outbound writes.
- The `excalidraw-viewer` controller (`src/views/excalidraw-viewer.js`) is extended with four new methods: `updateScene(elements)`, `getSceneElements()`, `setCollabHook(fn)`, `clearCollabHook()`. The hook is called from `handleChange` on every local canvas edit (immediately, NOT debounced — Yjs + the network handle coalescing, so the 1s save debounce would add a full second of latency for remote peers).
- **Race-condition fix for receiver canvas mount.** On the receiver, `showExcalidraw` is async (lazy-loads React), so the canvas doesn't exist when `confirmJoin`'s `requestAnimationFrame` fires. Binding now happens inside the `showExcalidraw().then()` callback in `renderActive` once the controller is ready.

### Changed — Share button visibility
- The Share button is now hidden only when a session is already active (use End instead). The per-viewer branches (PDF/image/csv/welcome) still hide it for read-only formats as before; the plain-text gate is gone, and the Excalidraw branch now shows it.

### Fixed — receiver language propagation (now inert, but documented)
- Previously, the host's `language` metadata was discarded on the receiver (`confirmJoin` stored only `result.title`). The receiver now branches on `result.language` to decide what kind of tab to create (`'excalidraw'` → Excalidraw canvas, `null` → plain text, anything else → text). Note: since the recent editor refactor removed per-language syntax highlighting, the language metadata is currently informational only — it round-trips correctly so future language-aware features can use it.

### Tests
- 9 new tests in `test/collab.test.js` covering the Excalidraw Yjs layer: round-trip, full-replace semantics, invalid-element skipping, nested object preservation, null-state safety, two-peer CRDT convergence via `encodeStateAsUpdate`/`applyUpdate`, and the `'self'` origin tagging that breaks the echo loop.
- 2 new tests in `test/documents.test.js` locking `shared + plain` (`.txt` collaboration) and `shared + excalidraw` (canvas collaboration) combinations on the document model.
- **292/292 tests pass** (was 281).

### Limitations (documented)
- Image elements embedded in an Excalidraw scene sync their metadata but the binary `files` dict is NOT synced over Yjs — the receiver sees placeholders for embedded images. Future work.
- Excalidraw cursor awareness (seeing the other peer's pointer move on your canvas) is not wired up; Yjs awareness supports it but Excalidraw's `onPointerUpdate` plumbing is a separate feature.
- The full-replace Yjs strategy sends the entire Y.Map on every change. Fine for typical drawings (<1k elements); per-field Y.Map merging is a future optimization for very large scenes.

## [0.21.11] - 2026-07-21

### Fixed — editor text and cursor alignment
- Removed the separate syntax-highlight overlay from edit mode. Visible text and the cursor now come from the same native textarea, eliminating cross-layer font, DPI, scroll, and wrapping drift.
- Disabled source-line wrapping in edit mode. Every source line now occupies one fixed-height visual row and matches exactly one gutter number; long lines scroll horizontally.
- Removed the obsolete editor syntax-highlighting setting and the hidden wrap-measurement mirror.
- Added regression coverage that rejects a second text-rendering layer and enforces fixed source rows.

## [0.21.10] - 2026-07-21

### Fixed — editor text, line numbers, and active row stay aligned
- Matched the syntax-highlight overlay width and height to the textarea's actual client area. The textarea's vertical scrollbar previously made its text viewport narrower than the overlay, so the two layers wrapped long lines at different words and every following line appeared one row apart.
- Removed the overlay-only `word-break` rule so both text layers use the same wrapping algorithm.
- Added a regression test that locks the overlay to the textarea viewport, including the scrollbar-reduced width.

## [0.21.9] - 2026-07-21

### Fixed — syntax-highlight overlay drift on wrapped lines (the "cursor points to one line but the text is elsewhere" bug)
- **The colored syntax-highlight overlay did not soft-wrap, but the textarea did.** The textarea is `white-space: pre-wrap; overflow-wrap: break-word` by default; `.editor-overlay` and its inner `<code>` were pinned to `white-space: pre`. So as soon as any line in the buffer was long enough to wrap, the overlay's colored text overflowed horizontally while the textarea's actual text wrapped onto a second visual row. Every line below the wrap then rendered the *overlay's* colors on a different row than the *textarea's* actual caret — colored text drifted upward, away from where you were actually editing. Fixed by setting `white-space: pre-wrap; overflow-wrap: break-word` on both `.editor-overlay` and `.editor-overlay > code` so the overlay's wrap rules are byte-identical to the textarea's. Also switched `.editor-overlay` from `overflow: auto` → `overflow: hidden` (with wrapping on, horizontal scroll is no longer needed or wanted).
- **Active-line highlight strip was on the wrong visual row after any wrapped line.** `updateActiveLineMarker()` used the formula `top = padTop + lineNum × linePx − scrollTop`, which assumes every logical line is exactly one visual row tall. The moment any prior line soft-wrapped, the strip landed on the wrong row. Rewrote it to sum the *actual* per-line heights from the gutter children (which already carry wrap-aware heights computed via the mirror element in `syncGutter`). Falls back to the simple formula only before the gutter is populated (first paint). Regression test added in `test/editor-gutter.test.js`.
- Measured against the running app: after the fix, overlay-line-top matches textarea-text-line-top within 0 px for every line in a buffer with wraps, and the active-line strip top matches the gutter number top within 0 px. Pre-fix these were off by 22 px per wrapped row above the caret.

## [0.21.8] - 2026-07-21

### Fixed — zero-drift editor line number gutter
- **Subpixel line-height drift completely eliminated.** Enforced integer pixel `linePx` (`Math.round(lineHeight)`) explicitly on `<textarea>`, `.gutter`, `.editor-overlay`, and `gutterMirror`. This forces native `<textarea>` line box heights to match `.gutter` DOM row heights to 0.00px precision across documents of any length.

## [0.21.7] - 2026-07-21

### Fixed — editor line number gutter typography alignment
- **Line numbers (gutter) vertical alignment fixed.** Synchronized `fontSize`, `lineHeight`, `paddingTop`, `paddingBottom`, and `fontFamily` from the editor `<textarea>` directly to `.gutter` and its child row elements (`.gutter > div`). This ensures line numbers match the exact line-box height and vertical baseline position of editor lines regardless of document length, font settings, or zoom level.
- **Zoom & font scaling gutter sync.** `applyZoom()` now scales `el.gutter.style.fontSize` and triggers `syncGutter()` on editor zoom/font updates so line numbers re-align dynamically.

## [0.21.6] - 2026-07-21

### Fixed — caret invisible under syntax highlighting
- **The text cursor (caret) was invisible in markdown and other highlighted files.** When `.highlight-on` flipped the textarea's text to `transparent` (so the colored syntax overlay could show through), browsers computed `caret-color` from `color` — which meant the caret inherited `transparent` and vanished. Pinned `caret-color: var(--fg)` on `.editor` so the caret is always a solid themed color regardless of the transparent-text overlay state. The previous comment claiming "caret-color is left untouched so the caret remains visible" was wrong; this fixes the actual bug.
- Editor `.editor::selection` now pins selection background to `var(--accent-soft)` so selected text is visible across all themes even when the editor text is transparent.

### Added — active-line highlight
- **A subtle tinted strip now marks the line containing the caret**, so you can always see where you are even when the text itself is transparent under the syntax overlay. The strip is painted by `.editor-wrap::before` and positioned via two CSS vars (`--active-line-top`, `--active-line-h`) updated by `editor.js` on input, click, scroll, and resize. The strip sits behind the textarea + overlay (z-index: 0) so it never obscures text or syntax colors.

### Changed — editor layering discipline
- `.editor` now has unconditional `position: relative; z-index: 1` (previously only under `.highlight-on`). This ensures the textarea paints above the wrap's `::before` active-line strip in both highlight-on and -off states.

## [0.21.5] - 2026-07-21

### Fixed — comprehensive editor layout overhaul
- **Line numbers (gutter) and text alignment fixed.** Previously the gutter was a flex sibling of the textarea, and the highlight overlay spanned the full editor-wrap width — so the overlay's text rendered ON TOP of the gutter area (where line numbers live) whenever syntax highlighting was on. Reworked the layout:
  - Gutter is now `position: absolute` (out of flex flow) at the left edge with its own opaque background and `z-index: 3` so it paints over anything underneath.
  - Textarea and overlay both span the FULL editor-wrap width and share the same coordinate system, with `padding-left: 64px` (= 44 gutter + 20 text inset) so their text starts AFTER the gutter strip. Their text positions are now perfectly aligned by construction.
- **Gutter numbers now align with soft-wrapped lines.** Previously each logical line got exactly one gutter row (22px) regardless of how many visual rows it wrapped to — so long paragraphs would drift the numbers below them out of sync. Now `syncGutter()` measures each logical line's rendered height via a hidden mirror element (matching the textarea's font, padding, and width) and sizes the corresponding gutter row to `rows × lineHeight`. Empty/short lines get one row; wrapped paragraphs get multiple rows. The result: line numbers always line up with their text, no matter how the content wraps.
- A `ResizeObserver` on the textarea re-syncs the gutter on window resize, sidebar toggle, theme change, or any other resize — so the alignment survives layout shifts.
- `.editor-wrap` now provides the visible editor background; the textarea's background is transparent (when highlight-on) so the syntax overlay behind it actually shows.

### Improved — share modal UX
- **End Session button redesigned**: now has an inline disconnect icon, becomes prominent (solid red, white text, bold) only when a session is actually active, and stays quiet/hidden before then. Clicking it correctly closes the share modal AND dismisses the "Live" status pill in the header.
- **Share modal status box** is now a styled card with a pulsing colored dot — green/accent when peers are connected, red on errors, grey when waiting. Reads as a real status indicator instead of plain text.
- Share modal is now slightly wider (`min-width: 480px`) so the invite URL + Copy button sit comfortably without truncation.
- The invite-link block (input + footnote) collapses with a transition once a peer connects — no need to keep showing "Copy" when the session is already live.

## [0.21.4] - 2026-07-21

### Fixed
- **MAJOR: editor text was invisible when syntax highlighting was on.** The textarea had `background: var(--bg)` (solid color) which completely covered the highlight overlay sitting behind it at z-index:0. Even though the textarea's text was made transparent (per the overlay technique), the solid background hid the overlay's colored text — so users saw a blank white editor pane while typing.
  - Fix: textarea background is now `transparent` when `.highlight-on` is active; the editor-wrap parent provides the visible background instead.
  - Verified with a headless browser + OCR: editor text now appears in both highlight-on and highlight-off modes (previously only worked in highlight-off).

## [0.21.3] - 2026-07-21

### Fixed
- **MAJOR: edit-mode preview was collapsing to ~96px wide**, causing rendered markdown to wrap one-word-per-line. The root cause was a CSS rule from v0.16.5 (`.markdown-body { width: 0 }`) that's correct for `#document` in view mode (where it's a row flex item and `width: 0 + flex: 1` means "grow to fill"), but wrong for `#preview` in edit mode (where it sits inside `.preview-pane`, a column flex container — there `width: 0` literally zeroes the width and `align-items: stretch` can't override an explicit width).Scoped `width: 0` to `.view-mode` only and added an explicit `width: 100%` rule for `.preview-pane > .markdown-body`. Verified with a headless browser + OCR: preview pane is now 631px wide and paragraphs wrap naturally across multiple words. This regression had been present since v0.16.5 but only became visible after the v0.21.0 collab work led users into edit mode more often.

## [0.21.2] - 2026-07-21

### Fixed
- **Share modal status logic was brittle:** opening Share while a session was already active reset the status to "Waiting…" even when peers were connected, and the End Session button only appeared after a peer joined (so the host couldn't cancel a stuck "waiting" session). Reworked into a single `refreshShareModal(status)` helper that drives the status text, link row visibility, and End button state from one place. The End Session button is now always available once a session is active.
- **Host-left wasn't tearing down the receiver's session:** when the host disconnected, the receiver's UI was notified but the underlying Yjs/Trystero session stayed alive, leaving a zombie session that blocked starting a new one. The host-left handler now reads the final Yjs state into the doc, marks it dirty (so the user is prompted to save), then calls `endSession()` cleanly.
- **Connection lifecycle hardening:** all `collab.bindEditor` / `collab.endSession` / `collab.unbindEditor` calls in main.js are now wrapped in try/catch so a collab hiccup never blocks normal editing or tab switching. The receiver's requestAnimationFrame after `joinSession` also re-checks `getStatus().active` before binding (defends against the user canceling mid-connect).
- **Receiver's tab now keeps its edits when the host leaves:** the doc content is captured from the live editor before teardown, and the tab flips to a normal unsaved doc (dirty flag set) so "Save as…" preserves the work.
- **Status pill now has an inline × button** to end the session without having to open the Share panel. The pill body still opens the panel.

### Changed
- **Share modal's "Close" button renamed to "Hide panel"** to make clear it doesn't end the session (the End Session button is the destructive action). Removed the `hidden` class from End Session in the markup — visibility is now driven entirely by `refreshShareModal` based on session state.

## [0.21.1] - 2026-07-20

### Fixed
- **"Could not start session: object is not iterable" when clicking Share:** the Trystero v0.25 API returns action objects (`{ send, onMessage, onReceiveProgress }`), not `[send, onMessage]` tuples. Updated the provider to use the object form. Also corrected `onPeerJoin`/`onPeerLeave` (now settable properties, not callback registrars) and the per-peer targeting option (`target`, not `to`).
- **Editing markdown felt broken after attempting to share:** local edits were echoing back through `setValue()` because the Yjs update from our own keystroke triggered our own remote-update handler, clobbering the caret on every key. Now tag our own edits with `transaction.origin = 'self'` and skip them in the remote handler.
- **Failed `startSession` left the Yjs doc + state half-initialized,** so subsequent Share attempts wrongly thought a session was already running. Now both `startSession` and `joinSession` tear down cleanly on failure.

## [0.21.0] - 2026-07-20

### Added
- **Real-time P2P collaboration:** invite someone to edit your document live, Google-Docs-style, over a direct peer-to-peer connection. No accounts, no servers, no setup beyond sharing a link.
  - **How to start:** open any markdown or plain-text document, click the new **Share** button in the toolbar (next to Present), copy the invite link, and send it to your collaborator. They click the link, mdpeek opens, and a shared tab appears with both of you editing the same document.
  - **Invite links:** `mdpeek://join?room=<16-char-id>`. Clicking the link on a machine with mdpeek installed opens the app and prompts to join. The custom URL scheme is registered with Windows at install time.
  - **Conflict-free editing:** powered by **Yjs** (a CRDT library). Both of you can type at the same cursor at the same time — concurrent edits merge deterministically and never conflict.
  - **Serverless P2P:** uses **Trystero** (WebRTC) with public BitTorrent trackers as a rendezvous. All traffic is direct between the two machines and encrypted via WebRTC's DTLS. We don't run any servers for this.
  - **Live cursors:** see your collaborator's cursor position + name in real time, rendered as a colored bar over the editor.
  - **Host owns the file:** the host's Save (Ctrl+S) writes to disk normally; the receiver's tab is a transient shared view. If the host ends the session, the receiver's tab converts to a local unsaved document they can "Save as…" to keep their copy.
  - **Status pill:** a pulsing "Live · N peers" indicator in the header shows the connection state. Click it to reopen the share panel.
  - **Smart close guards:** closing the shared tab, closing the app window, or quitting all prompt before tearing down the session (so you don't accidentally end a live session).
  - **Installer growth: +71 KB** (6.13 MB → 6.20 MB) — Yjs + Trystero + the deep-link plugin combined.
  - **Command palette:** "Share for live collaboration" and "End collaboration session" entries.

### Notes
- **Works on most home networks** out of the box. Strict corporate VPNs/firewalls and some cellular NATs may block WebRTC connections — in that case, the receiver sees a "could not reach the host" error and should try a different network. A paid TURN relay would fix this but isn't included (out of scope for v0.21.0).
- **Anyone with the invite link can edit.** Room IDs are 80-bit random (guessing is infeasible), but there is no authentication layer. Don't share sensitive documents publicly.
- **`mdpeek://` scheme registration** happens at install time. Users who upgrade from v0.20.0 (rather than installing fresh) may need to re-run the installer for the scheme to be registered.
- One collaboration session per app instance for MVP. Multiple simultaneous shared docs + chat sidebar + voice + mobile are out of scope for this release.
- Shared tabs are not persisted across restarts — they're tied to the live network session.

## [0.20.0] - 2026-07-20

### Added
- **Presentation mode:** turn any markdown document into a fullscreen slideshow by splitting on `---` (three or more hyphens on their own line). Click the new Present button in the toolbar (next to Export PDF) or use the command palette ("Start presentation"). Each slide gets its own centered article; navigate with the keyboard or by clicking the screen.
  - **Keyboard:** `→` `↓` `PageDown` `Space` = next, `←` `↑` `PageUp` = previous, `Home`/`End` = jump to first/last, `F` = OS fullscreen, `S` = toggle style, `Esc` = exit.
  - **Click:** on-screen arrows, or click the left/right half of the stage.
  - **Two switchable styles** (press `S`): **Deck** (dark backdrop, big centered text — looks like Keynote/PowerPoint) and **Reading** (uses your app theme + normal text size). Persists across sessions.
  - **YAML front-matter** is stripped automatically so it isn't read as slide 1.
  - **Docs with no `---`** still work — they open as a single-slide fullscreen reading view.
  - **Zero installer growth** (6.13 MB, same as v0.19.0) — no new dependencies; reuses the existing markdown renderer + app theme tokens.
  - Toolbar button + command palette entry are visible only for Markdown documents.

### Notes
- External file edits during a presentation are not live-synced to the slides; exit + re-enter to pick up changes.
- `---` inside a code fence is treated as a slide break (rare edge case; correct handling would require AST parsing).

## [0.19.0] - 2026-07-20

### Added
- **Live syntax highlighting in the editor:** code and markdown files now get colored as you type in edit mode. Uses a transparent-text overlay technique — the textarea stays native (caret, selection, IME, spellcheck all unchanged) while a `<pre><code class="hljs">` layer behind it shows the highlighted text.
  - Reuses the already-bundled highlight.js (~36 languages built-in, plus on-demand loading for extras like `dockerfile`, `toml`, `ini`).
  - **Zero installer growth** (6.13 MB, same as v0.18.3) — no new dependencies, just CSS + JS reuse.
  - Theme-aware: colors follow the active app theme automatically (light/dark/dracula/nord/etc.).
  - Works for markdown too — headings, bold, code spans, links, and fenced blocks get subtle color.
- **New setting:** Settings → Editor → "Syntax highlighting in editor" (default on). Toggle live without restart.

### Changed
- `initEditor` accepts `language` + `highlightEnabled` options; the shared editor instance re-applies the language on every tab switch.
- Editor `applyResult` / `insertAtCursor` now also re-highlight the overlay (programmatic value changes don't fire `input`).

## [0.18.3] - 2026-07-19

### Added
- **File operations in the explorer:** right-click any file or folder in the file tree to get a full context menu — **Cut** (Ctrl+X), **Copy** (Ctrl+C), **Paste** (Ctrl+V), **Rename** (F2), **Delete** (Del), plus "Search in folder…" on directories. Standard Windows-explorer UX backed by four new Rust commands:
  - `delete_path` — moves to the OS Recycle Bin via the `trash` crate (recoverable, never permanent).
  - `rename_path` — atomic rename with full-path destination + overwrite guard.
  - `copy_path` — recursive copy of files OR directories, always produces a non-colliding name (`foo (copy).md`, `foo (copy 2).md`, …).
  - `move_path` — Cut+Paste: fast atomic rename first, copy+trash fallback for cross-volume edge cases.
- **Inline rename editor in the tree:** Rename turns the row's name into a focused text input prefilled with the current name. For files, the extension stays unselected (matching Explorer). Enter commits, Esc cancels, blur commits. Rejects illegal Windows filename characters (`\ / : * ? " < > |`).
- **Keyboard shortcuts for tree ops:** Ctrl+X / Ctrl+C / Ctrl+V / Delete / F2 fire on the last-clicked tree row — but only when focus isn't in the editor or an input field, so normal text editing is never hijacked.
- **Cut visual feedback:** rows on the clipboard via Cut are dimmed + struck-through until pasted.
- **Smart delete confirmation:** the delete dialog lists how many open tabs will close (and how many have unsaved changes) BEFORE the delete happens, so you're not surprised by a second unsaved-changes prompt afterwards.

### Fixed
- **Settings → Changelog panel was invisible:** the `#changelog-content` div had a `markdown-body` class whose `width: 0` rule (intentional for the flex-driven document pane) collapsed the panel to nothing. Removed the class; the standalone `.changelog-body` CSS now styles every element (h1/h2/h3/p/ul/ol/li/a/code/pre/hr/strong) itself.

## [0.18.2] - 2026-07-19

### Added
- **"Open folder" action on the home screen:** The welcome card now has a fourth primary action alongside Open file / New note / Today's note. Opens the folder picker directly so the tiny folder icon in the explorer header is no longer the only way in. Shortcut hint `Ctrl+Shift+E` shown on the button.
- **Settings → Changelog panel:** Bundles `CHANGELOG.md` at build time (via Vite's `?raw` import — zero config, no new deps) and renders it as sanitized markdown inside a new dedicated settings category. Links in the changelog open in the system browser via the existing `plugin-opener` routing.
- **Settings → About panel:** New category with app logo, version, tagline, and two prominent buttons: **"View on GitHub"** (opens `https://github.com/sanketpatel32/Mdpeek`) and **"Report an issue"** (opens the issue tracker). Designed for discoverability of the project's source and contribution entry points.
- **Settings → Tips panel:** Split out from the old combined "Help" category into its own panel, with refreshed content covering image annotation, CSV viewing, folder-wide search, and pinnable tabs (all features added in v0.17–v0.18 that weren't previously documented in-app).

### Changed
- **Settings sidebar reorganized into 7 flat categories:** General, Appearance, Editor, Shortcuts, Tips, Changelog, About. The previous single "Help" category is split into Shortcuts + Tips, with Changelog and About added as new top-level entries. Each topic is now one click away.
- **Home screen responsive sizing:** Card width changed from a fixed `760px` cap to `min(820px, 94vw)` so wider windows use the extra room. Padding switched to `clamp()` so small windows get tighter spacing without overflowing. Added a mid-tier breakpoint at `880px` for ~700–900px windows.
- **Toolbar declutter — Save button now hides when not applicable:** The Save button (Ctrl+S) was previously always visible, including on the welcome screen and on read-only viewers (PDF / image / CSV / Excalidraw) where it does nothing. New `syncToolbarForDoc(doc)` helper, called once per render, hides it in those contexts. All other toolbar buttons were already correctly gated per-branch.

### Fixed
- **Toolbar button consistency:** Consolidated scattered visibility logic so the rules are documented in one place (`syncToolbarForDoc`), making future additions obvious.

## [0.16.5] - 2026-07-19

### Fixed
- **Root-cause fix for welcome screen height:** Properly established the full flex-chain from `body → .workspace-container → main#view-mode → article#document`. Changed `.view-mode` to `display: flex; flex-direction: row` (so TOC and document sit side-by-side) and gave `#document (.markdown-body)` `flex: 1; overflow-y: auto` so it claims all remaining space and scrolls independently. The `has-welcome` article now expands to fill the entire viewport height through native flexbox, without needing `height: 100%` hacks.

## [0.16.4] - 2026-07-19

### Fixed
- **Fixed startup welcome screen rendering:** Unified the welcome page startup path by routing empty launch states and error fallbacks through `renderActive()`. This ensures that class assignments, styling bounds, and Table of Contents (TOC) sidebar auto-collapsing are fully loaded and applied at initial startup, preventing sidebar shift on cold start.
- **Glassmorphism Welcome Card & Centering Scroll:** Added frosted-glass backdrop blurring (`backdrop-filter`) to the welcome card overlay. Changed alignment to `margin: auto` to prevent vertical overflow cutoff bugs on smaller screens, ensuring it scrolls gracefully without clipping.

## [0.16.3] - 2026-07-19

### Added
- **Material-style custom file glyphs:** Replaced generic file outline icons with distinct, lightweight SVG shapes for each file category: Markdown (M-symbol document), PDF (P-symbol document), Code (brackets `<>`), Image (mountains/sun outline), Vector Drawing (square/circle geometry), and Text (document lines).
- **Absolute Welcome Screen Centering:** Removed static height declarations and replaced them with robust, flexbox-native viewport adjustments to prevent vertical offset overflows.

## [0.16.2] - 2026-07-19

### Fixed
- **Fixed file type icons collapsing:** Added explicit CSS dimensions (`width`/`height` and `min-width`/`min-height`) to the `.file-icon` class in `base.css` to prevent browser flex layout engines from collapsing SVGs in tabs and directory tree views to 0px.
- **Fixed Welcome Screen off-center layout:** Gated the Table of Contents (`#toc`) sidebar visibility in `renderActive()` to collapse the sidebar when showing non-markdown documents (PDF, Excalidraw, Code files) and the Welcome Screen. This ensures that the Welcome card centers vertically and horizontally in the window without shifting.

## [0.16.1] - 2026-07-19

### Added
- **Explorer context menu settings toggle:** Added a toggle switch in the General Settings panel to register/unregister the "Open with mdpeek" context menu options in Windows Explorer (writing to current user registry HKCU, avoiding admin UAC requests).

## [0.16.0] - 2026-07-19

### Added
- **Frosted ambient home screen design:** Redesigned the welcome page to use modern radial-gradient ambient glow backdrops.
- **Fixed home screen layout alignment:** Fixed the layout vertical centering/height issue by adding flex column constraints and 100% height configuration to the `.markdown-body.has-welcome` layout parent.

## [0.15.9] - 2026-07-19

### Fixed
- **Optimized editor preview rendering:** Prevented Markdown preview parsing and DOM rendering tasks from running in the background when the preview pane is hidden (e.g., when editing `.txt` files or code files). Checking visibility via `offsetParent` bypasses unnecessary CPU overhead on every keystroke.

## [0.15.8] - 2026-07-19

### Added
- **Unified File Icons:** Replaced text badges in tabs with modern, lightweight SVG document icons that match the file explorer sidebar.
- **Harmonious File Type Color Palette:** Extended CSS file-icon color mappings to tabs and directory explorer for markdown (violet), pdf (red), image (green), code (purple), excalidraw (orange), and plain text (warm sand), creating a cohesive and scannable visual language.

## [0.15.7] - 2026-07-19

### Added
- **Editable code documents:** Enabled editing support for all code and configuration files (JavaScript, Python, JSON, CSS, TOML, YAML, etc.). Code files can now be toggled between a read-only syntax-highlighted preview and a full-width code editor (`Ctrl+E` or edit toggle).
- **Disk changes sync for editing code files:** Extended the file watcher disk reload functionality to hot-reload code files when edited externally, safely matching the unsaved edits preservation behavior used for Markdown files.
- **Images read-only restriction enforcement:** Enforced read-only safety for image documents in the mode toggle system.

## [0.15.6] - 2026-07-19

### Fixed
- **Lazy syntax highlighting update:** Dispatched a custom `hljs-language-registered` event when extra languages are dynamically loaded, prompting the active document to immediately re-render with syntax highlighting without requiring a tab switch or edit event.
- **PDF annotation zoom scaling:** Scaled drawing strokes (pen, highlighter) in the PDF viewer canvas by the current zoom level (`scale / 1.5`), maintaining stroke weight proportion relative to PDF content.
- **Accurate PDF drawing eraser:** Improved the eraser hit logic in `pdf-viewer.js` to perform a precise distance check to the stroke's coordinates, preventing accidental deletion of large/diagonal lines from hits in their bounding box empty space.

## [0.15.5] - 2026-07-19

### Added
- **Top-level Windows Explorer Context Menu integration:** Added top-level context menu options "Open with mdpeek" for all files and "Open folder in mdpeek" for directories via Windows Registry.
- **Explorer another folder picker:** Added an icon button in the File Explorer sidebar header to open another folder, and an "Open folder..." button in the empty file tree state.
- **Improved editor font family support:** Linked the editor's textarea font directly to the user-selected reading comfort font setting (supports Cascadia Code, Monospace, Serif, Helvetica, Inter, etc. with `!important` guards to secure overrides).
- **Settings page UI visual redesign:** Enhanced settings card layouts with elevated surfaces (`var(--bg-elevated)`), rounded card edges (`var(--radius-lg)`), soft shadows, and added click-scale active animations on sidebar categories and segmented button controls.

## [0.15.4] - 2026-07-19

### Fixed
- **File Explorer availability in Edit Mode:** Restructured the HTML workspace layout so that the File Explorer sidebar is a sibling to both View and Edit modes inside a common `.workspace-container`. This keeps the file tree sidebar fully accessible and interactive in both View and Edit modes.
- **Focus mode outline hiding:** Updated focus (zen) mode to also hide the file explorer sidebar when activated.

## [0.15.3] - 2026-07-19

### Added
- **Active outline section highlighting:** The Table of Contents sidebar now dynamically highlights the section header corresponding to the content currently scrolled into view.
- **Active tab accent line:** Active tabs now have a subtle accent bottom border indicating the selected document clearly.
- **Floating rounded scrollbars:** Scrollbar thumbs now use transparent borders and `background-clip: padding-box` to float beautifully without contrasting borders on sidebar and document views.
- **Welcome screen visual polish:** Welcome cards now utilize elevated backgrounds with a softer shadow, and primary/secondary buttons have premium hover shadow and translateY lift animations.
- **Active command palette line:** Active items in the command palette / quick switcher now have a distinct left border accent.

## [0.15.2] - 2026-07-19

### Added
- **Code line numbers:** Added a line-number gutter to the code viewer.
- **Clearer daily notes path configuration:** Added an explanatory dialog before the folder picker and displayed the path with a 'Choose...' button in settings.
- **Settings resize fix:** Fixed settings layout container height to prevent dialog resizing.

## [0.8.7] - 2026-07-16

### Fixed
- **The + button works again.** Moving the + button outside the scrollable tab
  strip (in v0.8.5) broke its click handler — it was caught by the tab-strip
  listener that no longer covered it. Now has its own dedicated listener.

## [0.8.6] - 2026-07-16

### Added — expanded font options
- **5 more font choices** in Settings → Appearance → Font: Inter / SF Pro,
  Helvetica / Arial, Verdana, Times New Roman, and Cascadia Code (in addition
  to System Sans, Serif, and Monospace). All use OS-installed font stacks —
  zero download, zero bundle cost. Falls back gracefully if a specific font
  isn't installed.

## [0.8.5] - 2026-07-16

### Fixed — tab scrolling
- **The + button no longer scrolls away.** The tab strip now has a pinned
  container: the scrollable tab list on the left, the + button fixed on the
  right. Scrolling through many tabs keeps + accessible at all times.
- **Mouse-wheel scrolling.** Vertical wheel now translates to horizontal scroll
  on the tab strip — standard mice (without trackpads) can now scroll through
  many tabs.
- **Active tab auto-scrolls into view.** Switching to a tab that's scrolled out
  of view now smoothly brings it visible.

### Added — font family setting
- **Font option in Settings → Appearance.** Choose between System Sans (default),
  Serif (Georgia), or Monospace for document text. Applied live via a CSS
  variable; persists across sessions.

## [0.8.4] - 2026-07-15

### Fixed — Excalidraw session persistence
- **Untitled Excalidraw tabs survive a restart.** Previously the `excalidraw`
  type flag was re-derived from the file path on restore — but untitled tabs
  have `path: null`, so the flag was lost. The tab restored as a markdown doc
  and displayed the raw Excalidraw JSON as text. Now `serialize()` persists the
  `plain`, `pdf`, and `excalidraw` flags explicitly, and `restore()` prefers
  the persisted flag over path-only derivation.

## [0.8.3] - 2026-07-15

### Fixed — stability (6 HIGH + 5 MEDIUM from code audit)
- **Confirm dialog listener leak** — `{ once: true }` listeners that never fired
  (resolved via button click) accumulated across dialog opens. Now properly
  removed in `done()`.
- **Tab-switch race condition** — rapid switching while PDF/Excalidraw was loading
  could leak controllers. Fixed with a monotonic render-generation counter;
  stale async results are torn down.
- **Unhandled async rejections** — `toggleMode()`, `closeTab()` (middle-click,
  context menu), and `win-maximize` now have `.catch()` guards.
- **File-changed data loss** — if a file changes on disk while you're mid-edit
  with unsaved changes, the external change is no longer silently clobbering
  your work. A toast notifies you and your edits are kept.
- **Find-bar NaN scroll** — `line-height: normal` (non-numeric) caused
  `scrollTop = NaN`. Added a `|| 20` fallback.
- **Excalidraw React root orphan** — if the initial React render threw, the root
  was orphaned. Now unmounts on failure before rethrowing.
- **Null guards** — `icoMax`/`icoRestore` in `syncMaxIcon()` now null-checked.
- **Shared `escapeHtml`** — consolidated 3 inline copies (pdf-viewer,
  excalidraw-viewer, tabs) into one shared `src/lib/escape.js` that escapes
  quotes too.
- **Dead code removed** — unused `PALETTE` export from pdf-viewer.js.

### Changed — settings UI redesign
- **Section grouping** — settings now organized into 3 sections (General,
  Appearance, Editor) with card-style containers and section titles, like macOS
  System Settings.
- **Hover rows** — individual setting rows highlight on hover within their card.
- **Row dividers** — hairline separators between rows in a section.
- **Sticky footer** — the Reset/Done footer has a top border separator; the
  Reset button is de-emphasized and turns red on hover.
- **Responsive** — on narrow windows, setting rows stack vertically (label on
  top, control below).
- **Toggle sizing** — toggle track normalized from 22px → 24px to match the
  height of selects and segmented controls.

## [0.8.2] - 2026-07-15

### Fixed — Excalidraw theme sync
- **Excalidraw canvas now follows the app theme.** Switching to a dark theme
  (Dracula, Nord, Tokyo Night, etc.) now switches the Excalidraw canvas to dark
  mode too. Switching back to a light theme reverts it. Works live — no tab
  re-open needed.

## [0.8.1] - 2026-07-14

### Fixed — Excalidraw rendering + startup stability
- **Excalidraw now actually renders.** The `store.open()` call was silently
  dropping the `excalidraw: true` flag, so new Excalidraw tabs were created as
  plain empty docs (hitting the welcome screen instead of the canvas).
- **Excalidraw CSS loaded.** The library ships its own stylesheet
  (`dist/prod/index.css`) which was never imported — without it the UI was
  completely unstyled. Now lazy-loaded alongside the JS modules.
- **Container height fix.** Excalidraw fills its parent and collapses to 0px
  without explicit height. The host container now has `height: 100%` +
  `overflow: hidden`.
- **Startup crash recovery.** The entire startup IIFE is now wrapped in a
  try/catch — if anything throws (corrupt session, render error, module load
  failure), the app falls back to the welcome screen instead of leaving the
  user staring at a blank window ("sometimes it doesn't open").
- **`renderActive()` errors caught.** The `store.on('change')` handler now
  catches render errors and shows the welcome screen as a last-resort fallback,
  preventing the app from freezing on a tab switch.

## [0.8.0] - 2026-07-14

### Added — Excalidraw canvas
- **Full Excalidraw integration** — a new tab type that gives you the complete
  Excalidraw drawing canvas: shapes, text, arrows, freehand, images, eraser,
  laser, pan/zoom, selection/move/resize, and built-in export (PNG/SVG via
  Excalidraw's hamburger menu).
- **Three ways to open:** Settings → New tab format → Excalidraw, then click `+`;
  or drag-drop a `.excalidraw` file; or double-click a `.excalidraw` file in
  Explorer (mdpeek registers in the "Open with" menu).
- **Auto-save** — drawings are saved to the tab's content as JSON (debounced 1s),
  so switching tabs and back preserves your work. Ctrl+S saves to disk as a
  standard `.excalidraw` file, openable in any Excalidraw instance.
- **Lazy-loaded** — React + ReactDOM + Excalidraw (~390 KB gzip combined) only
  download when you open an Excalidraw tab. Markdown and PDF users pay zero
  cost; startup time is unchanged.
- Tab badges now show the file type: **MD** for markdown, **PDF** for PDFs,
  **EX** for Excalidraw (previously all saved files showed "MD").

### Weight
- Installer: 4.48 MB → **~5.3 MB** (React + Excalidraw bundled into `dist/`,
  fetched on demand only when an Excalidraw tab is opened).

## [0.7.2] - 2026-07-14

### Added
- **PDF page-number badge** — a small "X / Y" pill appears at the bottom-center
  of the document pane while scrolling a PDF, showing your current page and the
  total. It auto-fades after 1.2s of inactivity.

### Confirmed
- The drawing/annotation toolbar button is verified PDF-only (it was already
  hidden on non-PDF tabs; this confirms and documents the behavior).

## [0.7.1] - 2026-07-14

### Fixed — PDF marker + text selection
- **Text selection now works.** The text-layer CSS was missing the
  `font-size: calc(var(--text-scale-factor) * var(--font-height))` rule that
  pdf.js relies on — without it, the transparent spans were zero-sized and
  invisible to selection. Also sets `--scale-factor` on the container so the
  calc resolves at the right size.
- **Drawing is smooth.** Strokes now use quadratic curve smoothing (midpoint
  method) instead of straight line segments, eliminating the jagged corners at
  high drawing speed. Active strokes are full-re-rendered on each pointer move
  (sub-millisecond) for seamless curves.
- **Highlighter looks clean.** Removed `globalCompositeOperation: multiply`
  (which produced muddy dark overlaps on transparent canvas) — highlighter now
  uses `globalAlpha: 0.35` only, matching how real highlighters layer.
- Single-point strokes (dots) now render as filled circles instead of
  invisible zero-length lines.

## [0.7.0] - 2026-07-13

### Added — PDF text selection, search, and drawing annotations
- **Text selection** — drag to select text inside a PDF, just like a normal web
  page. Copy with Ctrl+C. Works via a transparent text layer (pdf.js
  `TextLayer`) overlaid on each page.
- **In-PDF search** — Ctrl+F now searches inside PDFs. Matches are highlighted
  across all pages; next/prev scrolls through them. The find bar dispatches to
  a dedicated PDF search path that extracts text per page (cached after first
  search for instant next/prev).
- **Drawing annotations** — a floating toolbar (pen, highlighter, eraser, 5
  colors, clear-all) lets you mark up PDFs. Click the pen/pencil icon in the
  toolbar (appears only on PDF tabs) to open it. Annotations are session-only
  (clear on tab close). Strokes re-render correctly on zoom.

## [0.6.0] - 2026-07-13

### Added — PDF viewing
- **Open and view `.pdf` files** inside mdpeek. Drag-drop, Ctrl+O, or
  double-click a PDF in Explorer (mdpeek registers in the "Open with" menu).
  Pages render cleanly as stacked canvases with crisp HiDPI support.
- **Lazy-loaded** — pdf.js (~125 KB + worker) only downloads when you actually
  open a PDF. Markdown-only users pay zero cost; startup time is unchanged.
- **Read-only** — PDFs have no edit mode (the toggle is hidden). Zoom (Ctrl+= /
  Ctrl+-) scales the rendered pages.
- **Memory-safe** — switching away from a PDF tab tears down the viewer
  (cancels pending renders, frees the pdf.js document). Switching back reloads
  and restores your scroll position.
- Pages render lazily as you scroll (IntersectionObserver), so large PDFs
  don't try to render everything at once.
- Corrupt or encrypted PDFs show a friendly error instead of crashing.
- The PDF bytes are loaded via the Tauri asset protocol — they never pass
  through the text-based content channel, so binary never touches String.

### Changed
- File dialog now offers a PDF filter (and "All files").
- The Rust file-reading commands return empty content for `.pdf` paths instead
  of failing on UTF-8 decode of binary bytes.
- `.pdf` registered as a Windows file association (mdpeek appears in "Open with").

## [0.5.2] - 2026-07-13

### Added
- **Line numbers toggle** in Settings — turn the editor's line-number gutter on
  or off. Off gives a cleaner, distraction-free writing surface (the editor
  expands to full width). Default on. Applies immediately and persists.

## [0.5.1] - 2026-07-13

### Added — 4 new themes + reading comfort
- **GitHub** and **GitHub Dark** — GitHub.com's actual palettes (cool grey
  surfaces, GitHub-blue links).
- **Tokyo Night** — Enkia's deep-blue nightscape with pastel accents.
- **Catppuccin (Mocha)** — the cozy warm-dark palette with soft pastels.
- All four appear in both the theme dropdown and the settings dialog, each with
  a color-swatch preview.
- **Font size** setting (Small / Medium / Large / Extra Large) — the base size
  for document text. Zoom multiplies this, so the controls compose naturally.
- **Line spacing** setting (Compact / Normal / Relaxed) — vertical rhythm
  between lines.

### Changed — theme polish
- **Alert callouts are now theme-aware.** GFM `> [!NOTE]` / `[!TIP]` /
  `[!IMPORTANT]` / `[!WARNING]` / `[!CAUTION]` callouts previously used
  hardcoded GitHub-light colors that looked wrong on Dracula, Nord, Solarized
  Dark, and other dark themes. Each theme now defines its own alert palette via
  CSS variables.
- Nord's muted-text color tuned down (`#81a1c1` → `#6c7a93`) so secondary text
  reads as muted rather than as a second accent.
- New dark themes get per-theme shadow tuning so elevated surfaces (modals,
  cards) read clearly.

## [0.5.0] - 2026-07-13

### Added — markdown engine overhaul
- **Footnotes** — `text[^1]` with a `[^1]: note` definition now renders a real,
  clickable footnote reference and a footnotes section at the bottom of the
  document. Previously this syntax produced a broken link.
- **Heading IDs** — every heading gets a GitHub-style slugified id
  (`## Hello World` → `id="hello-world"`), so in-document `#anchor` links and
  the table of contents point at stable targets. Duplicate headings get
  `-2`, `-3` suffixes.
- **GFM alert callouts** — `> [!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`,
  and `[!CAUTION]` blockquotes render as themed callout boxes with a colored
  left border, tinted background, and an icon + title line (matching GitHub).
- **Task list styling** — `- [x]` / `- [ ]` checkboxes now render as custom
  accent-colored boxes with a check mark; completed items are muted.
- **More syntax-highlight languages** — Dockerfile, TOML, INI, Makefile, LaTeX,
  Nginx, Diff, Protobuf, and Groovy are now highlighted (dynamically loaded on
  first use, so they add zero KB to the initial download).
- **Link hardening** — every link in rendered markdown now carries
  `target="_blank"` + `rel="noopener noreferrer"` (defense in depth alongside
  the system-browser routing).
- **Render cache** — identical markdown is now cached (LRU, 64 entries), so
  tab switches and repeated edit-mode preview renders skip re-parsing.

### Changed
- `buildToc` reuses the renderer's slugified heading ids instead of always
  assigning generic `h-N` ids.

### Tests
- Renderer tests grew from 14 → 22 (heading ids + dedupe, footnotes, alerts,
  task lists, link hardening, render cache). 89/89 pass.

## [0.4.6] - 2026-07-13

### Added — settings dialog
- **Settings modal** — a gear icon in the toolbar opens a single dialog listing
  every preference. No more hunting through separate menus.
- **New tab format** — choose whether the `+` button (and Ctrl+N) creates a
  Markdown document or a Plain Text document. Plain-text tabs open as a
  full-width editor with no preview, just like `.txt` files.
- **New tab opens in** — set whether new Markdown tabs start in View or Edit
  mode.
- **Theme** picker, **close-button action** (Ask / Tray / Quit), and **Find:
  match case** default are all surfaced here too. Theme and find-case apply
  live; the rest take effect on the next relevant action.
- **Reset to defaults** restores everything in one click.
- Esc or clicking outside the card closes the dialog.

### Changed
- `createDocument` and `store.open` now accept an explicit `plain` override so
  a fresh Untitled tab can be plain text without a `.txt` path. Existing
  callers are unaffected (the param is optional with the old derive-from-path
  behavior as the default).

## [0.4.5] - 2026-07-13

### Fixed — find bar focus bugs
- **Find bar no longer loses focus while typing** (Issue 1). Previously every
  keystroke in the find input triggered a re-search that called
  `editor.focus()`, yanking focus back to the textarea — so typing "m" would
  disconnect the bar and you had to click back in for each letter. The
  background search now updates the textarea selection WITHOUT stealing focus;
  focus moves to the editor only on explicit navigation (Enter / next / prev).
- **First character no longer swallowed after find** (Issue 2). The match
  selection left in the textarea could eat the first character typed after
  closing find. Closing the bar now collapses the selection to a caret so the
  next keystroke inserts cleanly.

## [0.4.4] - 2026-07-13

### Added — unified find (Ctrl+F)
- **Find now works in BOTH view and edit mode.** Previously Ctrl+F only
  searched the editor textarea; in view mode (the default) it did nothing.
  Now one find bar handles both.
- **In view mode**, matches are highlighted inline in the rendered document
  (`<mark>` chips), the current match is emphasized, and the view scrolls to
  it. Matches inside code blocks (highlight.js spans) are found too.
- **Idempotent bar.** Pressing Ctrl+F repeatedly never stacks listeners or
  duplicates the bar — one element, created once, toggled via `.hidden`.
- **Case-sensitive toggle** (the `Aa` button) — default case-insensitive,
  click to match exact case. Remembered across sessions.
- **Seed from selection** — opening find with text selected pre-fills the
  query (single-line selections only).
- **F3 / Ctrl+G repeat** — F3 or Ctrl+G finds the next match, Shift+F3 or
  Ctrl+Shift+G the previous, even after the bar is closed.
- **Esc clears then closes** — first Esc clears the query and highlights,
  a second Esc closes the bar.
- **Count display** shows `n/total`; the input outline turns red when there
  are no matches.

### Changed
- The find bar moved out of `editor.js` into a standalone global module
  (`src/views/find-bar.js`) that owns the whole feature. The editor's public
  API gained `textarea()` and `focus()` accessors so the find module can drive
  selection without duplicating state.

## [0.4.3] - 2026-07-13

### Changed — custom window controls
- **Custom title bar buttons** — replaced the OS-native minimize / maximize /
  close buttons with mdpeek-styled controls in the top-right. Minimalist glyphs
  (`−`, `□`/`❐`, `✕`) that pick up the active theme; the close button turns red
  on hover (Windows / Edge convention).
- **Draggable header** — the empty header area now moves the window, and
  double-clicking it toggles maximize, as expected for a frameless window.
- The maximize button icon automatically swaps between the box and the restore
  glyphs, staying correct even when you maximize via `Win+Up` or snap layouts.
- **Minimize vs. close, clarified** — the `−` button minimizes to the taskbar;
  the `✕` button still opens the existing Minimize-to-tray / Quit dialog
  (unchanged from v0.4.0). Added the required window permissions to the
  capability file.

## [0.4.2] - 2026-07-13

### Added — theme picker
- **Six themes** — the light/dark toggle is now a dropdown with **Light**, **Dark**,
  **Solarized Light**, **Solarized Dark**, **Dracula**, and **Nord**. Each theme
  restyles the whole UI (surfaces, accents, syntax highlighting) consistently.
- **Color-swatch previews** — each theme in the dropdown shows a two-tone chip so
  you can tell themes apart at a glance. The active theme is marked with a check.
- **Matching code highlighting** — code blocks swap their highlight.js theme
  (github / github-dark / solarized-light / solarized-dark / dracula / nord) to
  stay consistent with the selected UI theme.
- Your choice persists across sessions; the dropdown closes on outside-click or
  `Esc`.

## [0.4.1] - 2026-07-13

### Changed
- **Unsaved-tab warning redesigned** — replaced the OS-native `confirm()` dialog
  with an in-app modal that matches mdpeek's aesthetic (rounded card, macOS-style
  shadows, warning icon, danger-colored discard button).
- Single-tab close now offers three choices: **Cancel**, **Save first**, and
  **Discard**. "Save first" runs the save flow and only closes once saved.
- Multi-tab close (Close others / Close to the right / Close all) shows one
  combined dialog with the dirty-tab count.

## [0.4.0] - 2026-07-13

### Added — system tray + minimize-to-tray
- **System tray icon** — mdpeek now lives in the Windows system tray (bottom-right
  icon area). Left-click the tray icon (or double-click) to show the window.
  Right-click for a menu: **Show mdpeek** / **Quit mdpeek**.
- **Close dialog** — clicking the window close button no longer exits. Instead
  a dialog asks: **Minimize to tray** or **Quit**? A "Always do this (don't ask
  again)" checkbox remembers your choice for future closes.
- Reset the remembered choice by clearing site data, or it can be extended
  later with a settings panel.

### Changed
- This is a minor version bump (0.3 → 0.4) because the close behavior changed
  meaningfully: the app stays alive in the background by default until you
  explicitly quit.

## [0.3.5] - 2026-07-13

### Fixed
- **Zoom shortcuts (Ctrl+= / Ctrl+- / Ctrl+0) now actually fire.** The handler
  was on the bubble phase; when the editor textarea had focus, WebView2's
  default zoom handling could consume the keystroke before it reached our
  window-level listener. Moved to the capture phase so we intercept the keys
  before the webview's defaults run.

## [0.3.4] - 2026-07-13

### Fixed
- **Zoom shortcuts now match reliably** — Ctrl+= / Ctrl+- / Ctrl+0 were checking
  the raw `e.key` instead of the normalized lowercase value, causing them to
  miss on some keyboard layouts. Now uses the same normalized key as the other
  shortcuts, and also handles `_` (Shift+-) as a zoom-out trigger.
- **Edit button works on untitled tabs** — clicking Edit on a fresh Untitled
  tab used to do nothing (the welcome-screen check blocked it). Now it opens
  the editor so you can start writing immediately. The welcome screen only
  shows for view mode; edit mode always shows the editor.

## [0.3.3] - 2026-07-13

### Added
- **Version status button** in the toolbar (pill-shaped, right of zoom-in).
  Shows the current version with a colored status dot:
  - **Grey, pulsing** — checking for updates
  - **Green** — you're on the latest version
  - **Blue, pulsing** — an update is available
  - **Red** — update check failed (network error, etc.)
  Click the button to manually check for updates, or to install a pending
  update immediately instead of waiting for the toast.

## [0.3.2] - 2026-07-13

### Fixed — critical bugs (from code-quality audit)
- **Multi-tab editor corruption** — switching between edit-mode tabs stacked
  duplicate keydown/input listeners on the shared `<textarea>`. Every editor
  action (Tab, Enter, auto-pair, Ctrl+B) applied N times, corrupting content.
  The outgoing tab's editor instance is now destroyed on switch.
- **Session data loss** — the session only persisted on the FIRST edit per tab
  (markDirty emitted 'change' once). A crash after typing a paragraph lost
  everything but the first character. Now re-persists 1s after typing stops.
- **Edit-mode typing lag** — mermaid diagrams (expensive layout engine) were
  re-rendering on every keystroke in the live preview. Now skipped in edit
  mode; diagrams render fully in view mode.
- **Dropzone blur broken on WebKit** — added missing `-webkit-backdrop-filter`.
- **Re-render flicker** — the global `body *` color transition was animating
  freshly rendered markdown elements on every keystroke. Scoped to UI chrome.

### Changed — macOS premium design
- **Refined color palette** — warmer neutrals (Apple-style `#1d1d1f` text,
  `#f9f9fb` surface), macOS system blue (`#0071e3`), softer borders.
- **Dark mode overhaul** — true macOS dark-mode neutrals (`#1c1c1e` bg,
  `#2c2c2e` elevated), brighter accent (`#0a84ff`).
- **Softer shadows** — two-layer macOS-style shadows (ambient + key) replace
  the flat single-layer ones.
- **Larger radii** — 8px default (was 6px), 12px large (was 10px), 5px small
  (was 4px) for friendlier, more polished corners.
- **Header** — hairline border replaces heavy box-shadow for a cleaner top bar.
- **Welcome screen** — larger 84px logo with deeper shadow, tighter heading
  letter-spacing (-0.02em).
- **Active tabs** — subtle shadow + softer border for a floating-card feel.

## [0.3.1] - 2026-07-06

### Added — smooth animations throughout
- **Welcome screen** staggered entrance: logo, title, description, and hints
  cascade in with a fade-up over ~500ms.
- **Document content** fades + rises in subtly when you switch tabs or open a
  file (view mode only; the edit-mode live preview doesn't flicker).
- **Sidebar** now slides away smoothly instead of snapping (width + opacity
  transition replaces the old `display: none` toggle).
- **Toast** springs in with a subtle overshoot (back-out easing) for a more
  tactile feel.
- **Context menu** scales in from the click point.
- **Copy button** on code blocks scales in on hover instead of a bare fade.

### Changed — micro-interactions
- **Tabs** lift 1px on hover; active tabs stay grounded.
- **Toolbar buttons** depress (scale 0.94) on click.
- **Close buttons** scale from 0.7 → 1 on hover, with a bump to 1.12 on hover.
- **New-tab (+) button** scales up on hover, down on press.
- Shared `--ease` token (ease-out-quart) added for consistent motion curves.

## [0.3.0] - 2026-07-06

### Changed — UI refinement pass (impeccable)
- **Blockquotes redesigned** — removed the colored side-stripe border (a banned
  pattern) in favor of a full border + neutral surface tint. Reads as a calmer,
  more integrated callout.
- **Tinted neutrals** — the light theme no longer uses clinical pure `#ffffff`
  for the page background. Neutrals are tinted ~0.5% toward the blue accent,
  giving surfaces subtle warmth without being perceptibly "blue." Shadow colors
  also shifted off pure black.
- **Motion curves** — all transitions and the toast animation now use an
  ease-out-quart cubic-bezier instead of generic `ease`, per the motion law.
  State changes decelerate naturally.
- **Keyboard focus on tabs** — tabs now show a visible focus ring on keyboard
  navigation (previously only mouse hover/active states existed).

### Fixed
- Removed em dashes from user-facing copy (tooltips, toasts) per copy rules.

## [0.2.9] - 2026-07-06

### Changed — startup performance
- **61% smaller entry bundle** — switched from the full `highlight.js` build
  (190+ languages, ~1MB) to the curated "common" subset (~36 languages, ~300KB).
  Covers js, ts, python, rust, go, java, c, cpp, c#, bash, json, yaml, sql, html,
  css, markdown, and more — unknown languages still fall back to plaintext
  gracefully. Entry chunk: 1,271 KB → 498 KB (413 KB → 161 KB gzipped).
- **Parallel session restore** — when reopening the app with multiple tabs,
  file contents are now read from disk concurrently instead of one at a time.
  Restoring N tabs is now a single round-trip's wait, not N.

## [0.2.8] - 2026-07-06

### Fixed
- **Links now open in the system browser** — clicking an `http(s)` / `mailto` /
  `tel` / `sms` link inside rendered markdown used to navigate the app's own
  WebView, leaving mdpeek showing the linked page instead of the document.
  External links are now routed through the OS default browser via
  `tauri-plugin-opener`. In-document `#anchor` links (table-of-contents
  navigation, footnotes) still scroll within the document as before.

## [0.2.7] - 2026-07-06

### Added
- **Right-click context menu on tabs** — Close, Close others, Close to the
  right, Close all. Items that would be no-ops are disabled (e.g. "Close to
  the right" is greyed out on the rightmost tab). When closing multiple tabs,
  a single combined confirm covers all unsaved changes instead of one dialog
  per tab.

## [0.2.6] - 2026-07-03

### Added
- **Notepad-style editing for `.txt` files** — plain-text files now open
  directly in a full-width editor with no markdown preview pane, no "Source"
  header, and no view/edit toggle. Markdown features (smart Tab, list
  continuation, auto-pair, find bar, gutter) still work; only the preview and
  its affordances are hidden. `Ctrl+E` is a no-op for plain docs.

## [0.2.5] - 2026-07-02

### Fixed — stability & cleanup pass
- **View-mode scroll now restores on tab switch** — `scrollY` was persisted and
  restored but never actually applied; switching away from a doc and back used
  to lose your reading position.
- **Unhandled promise rejections** in the `file-changed` and `open-file`
  listeners are now caught and surfaced as toasts instead of failing silently.
- **Mermaid render IDs** switched from `Math.random()` to a monotonic counter,
  preventing duplicate SVG IDs during rapid re-renders in edit mode.
- **Mermaid error nodes** now clear any partial SVG before showing the error
  placeholder, preventing DOM accumulation across re-renders.
- **Release script** (`make-release.js`) rewritten so any failure exits
  non-zero — previously a thrown error inside the dynamic import left the script
  reporting success with no updater manifest uploaded.

### Removed — dead code
- Collapsed a confused dead branch in `handleEnter` (both ternary arms were
  identical) to a single clear line.
- Removed unused `clearSession` export from `persistence.js`.
- Un-exported internal `enhanceCodeBlocks` helper from `renderer.js`.
- Normalized error messages via a `fmtErr()` helper (handles JS Errors, strings,
  and unknown rejections consistently).

## [0.2.4] - 2026-07-02

### Added
- **`.txt` file support** — plain text files now open the same way as Markdown
  (double-click → Open With, drag-and-drop, file dialog). Registered as a
  separate "Plain Text" association (distinct ProgID) so it shows correctly in
  the Windows Open With menu rather than being labelled "Markdown Document".

## [0.2.3] - 2026-07-02

### Changed
- **Redesigned app icon** — replaced the document+arrow design with a bold,
  unambiguous white "M" (for Markdown) on a blue rounded tile. The simpler
  shape stays crisp and recognizable at every size, from 16px taskbar to 512px
  welcome screen.
- **Icon consistency fix** — the welcome-screen/favicon icon is now generated
  from the same source as the taskbar and installer icons (previously each was
  resized independently, causing visible differences).
- Stopped tracking mobile (`android/`/`ios/`) icon sets that `tauri icon`
  regenerates — not used by this Windows-only app.

## [0.2.2] - 2026-07-02

### Added
- **Copy button on code blocks** — hover any fenced code block in the rendered
  view to reveal a copy button (top-right). One click copies the code to the
  clipboard with a checkmark confirmation. Works in both view and edit-preview
  panes.

## [0.2.1] - 2026-07-01

### Changed
- **New app icon** — replaced the previous illustration with a clean,
  simple logo (blue rounded tile + white document + down-arrow) that renders
  crisply at all sizes, including the 16px taskbar. Eliminates the black jagged
  edges visible on the old icon at small sizes.

### Removed
- Dropped the redundant filename label from the right side of the toolbar —
  the active file's name is already shown in its tab.

## [0.2.0] - 2026-07-01

### Added — editor overhaul
- **Line-number gutter** on the source pane, synced to scroll.
- **Smart Tab / Shift+Tab** — inserts 2 spaces at the caret; indents or outdents
  every selected line.
- **List continuation** — pressing `Enter` on a `- item` or `1. item` line
  inserts a new matching marker (ordered lists increment). `Enter` on an empty
  list item exits the list. `Enter` after an unclosed ` ``` ` fence closes it.
- **Auto-pair** — typing `(` `[` `{` inserts the closer and skips over it when
  retyped; `"` `'` `` ` `` pair when not adjacent to a word char; Backspace on
  an empty pair deletes both.
- **Markdown wrap shortcuts** — `Ctrl+B` / `Ctrl+I` / `` Ctrl+` `` wrap the
  selection in `**` / `*` / `` ` `` (toggle off if already wrapped).
- **Find** — `Ctrl+F` opens a find bar with live match count and next/prev
  navigation (`Enter` / `Shift+Enter` / `F3`), `Esc` to close.

### Fixed
- Switching tabs in edit mode no longer loses the caret position or scroll
  offset — each tab's editor state is now captured on switch and restored on
  return (previously only the text was preserved).

## [0.1.4] - 2026-07-01

### Added
- **Zoom in / zoom out**: toolbar buttons (magnifier ±) or `Ctrl+=` / `Ctrl+-`.
  `Ctrl+0` resets to 100%. Zoom level persists across launches. Range 50%–300%.

### Fixed
- Sidebar toggle now reliably collapses/expands the TOC pane (the `.toc:empty
  { display: none }` rule was interfering; removed it and switched the collapsed
  state to a clean `display: none`).

## [0.1.3] - 2026-07-01

### Added
- **Sidebar toggle**: collapse/expand the table-of-contents sidebar with the
  toolbar button (panel icon) or `Ctrl+B`. State persists across launches.

## [0.1.2] - 2026-07-01

### Fixed
- Switching to an empty/new tab no longer leaves the previous document's table
  of contents visible in the sidebar. The TOC is cleared when the welcome
  screen is shown.

## [0.1.1] - 2026-07-01

### Fixed
- Clicking `+` (new tab) now shows the welcome screen, not a blank page. Any
  empty untouched tab displays the welcome hero until content is added.
- Tab styling polished: clearer active state (surface background + border),
  subtle "MD" file-type badge on saved-file tabs, close button fades in on
  hover, close-on-hover turns red, better spacing.

## [0.1.0] - 2026-07-01

### Changed
- **Tabs merged into the header** (browser/VS Code style): tabs sit on the left
  edge of the top bar; toolbar buttons (Open/Save/Edit/Theme) moved to the right.
  The separate tab strip below the header is gone — one clean row.
- Toolbar buttons are now icon-only (no text labels) to save horizontal space
  for tabs. Tooltips explain each.
- Edit-mode toggle button shows an active (accent) state when editing.
- Active tab shown with accent-soft highlight instead of a bottom border.

### Fixed
- Fresh launch now reliably shows the welcome screen. Blank untouched Untitled
  tabs are no longer persisted to / restored from the session, so a relaunch
  with no real files shows the welcome hero (not an empty tab).

## [0.0.9] - 2026-06-30

### Changed
- Fresh launch now shows the welcome screen (Open / drag-drop / shortcut hints)
  instead of an empty Untitled tab. A blank tab is still one Ctrl+N away.
- Removed the mdpeek logo + wordmark from the toolbar; the toolbar now spans
  the full header width (more room for the file name and future controls).
  The logo still appears on the welcome screen.

## [0.0.8] - 2026-06-30

### Added
- **Multi-tab editing**: open multiple files as tabs in one window. Open via
  drag-drop/Ctrl+O, Ctrl+N for a new blank tab, or double-click a .md while
  mdpeek is running (opens as a tab in the existing window, not a new one).
- **Session restore**: reopen mdpeek and your tabs come back. Open file paths +
  active tab + Untitled-tab contents persist to localStorage; file contents are
  re-read from disk on launch.
- Tab strip UI: clickable tabs, × or middle-click to close, dirty indicator (●),
  unsaved-changes confirm dialog on close.
- Single-instance: a second launch focuses the running window and forwards the
  opened file as a new tab.
- New shortcuts: `Ctrl+N` new tab, `Ctrl+W` close tab.
- Multi-file drag-drop: dropping several .md files opens each as its own tab.

### Changed
- Major internal refactor: single-document `state` replaced by a `DocumentStore`
  (pure-logic, 29 unit tests). Toolbar/shortcuts/watcher/live-reload all
  operate on the active document.

### Fixed
- (Refactor-quality) Switching away from an edit-mode tab now preserves unsaved
  textarea content; closing a tab frees its editor listeners.

## [0.0.7] - 2026-06-30

### Changed
- Document content now fills the full window width (removed the 1100px
  `max-width` cap and the `margin: 0 auto` centering that left empty side
  margins). The scrollbar sits flush at the right edge of the window, aligned
  with the content. Side padding scales down on narrow windows (≤900px).

## [0.0.6] - 2026-06-30

### Fixed
- Double-clicking a `.md` file (with mdpeek set as default) now actually opens
  it. Root cause: the old `setup` hook emitted an `open-file` event during app
  startup, before the frontend listener was registered — a race the event lost.
  Replaced with a pull-based `get_initial_file` command the frontend invokes
  once the DOM is ready, so there's no race.

## [0.0.5] - 2026-06-30

### Fixed
- Welcome-screen logo was broken in the installed app (404 on `/icon.png`).
  Root cause: Vite only bundles files under `public/` or imported assets; the
  root `icon.png` wasn't served. Fixed by adding `public/icon.png`.
### Changed
- Document pane now uses the full window width up to ~1100px (was capped at
  780px, leaving large empty side margins). Side padding scales with window
  width; widens further on large monitors (≥1400px).

## [0.0.4] - 2026-06-30

### Added
- Version badge on the welcome screen (visible marker for confirming the
  running version after an auto-update).
- `scripts/copy-release.js` now matches the exact version being built, so it
  can't pick up a stale installer left in the nsis output dir from a previous
  build. (This was a real bug found during install testing — v0.0.3 builds
  were shipping the v0.0.1 binary.)

## [0.0.3] - 2026-06-30

### Added
- **File association**: `.md`, `.markdown`, `.mdx` now appear in the Windows
  "Open with" menu. Double-clicking a file with mdpeek set as default opens it
  directly. Registered via a custom NSIS hook (`src-tauri/nsis/file-assoc.nsh`).
- **Auto-update**: on startup the app checks GitHub Releases for a new version;
  if found, a click-to-install toast appears (downloads the signed installer,
  launches it elevated, and relaunches). Configured via `tauri-plugin-updater`
  with a self-generated signing keypair. Per-machine install means UAC prompts
  on each update — expected for Program Files apps.
- `scripts/make-release.js`: signs the installer, generates `latest.json`, and
  uploads both to the GitHub Release for the current version.

### Changed
- Updated bundled `latest.json` endpoint to `github.com/sanketpatel32/Mdpeek`.

## [0.0.2] - 2026-06-30

### Added
- Modern minimal UI redesign: branded header with logo + wordmark, icon toolbar
  buttons with hover/active states, grouped toolbar with separators, styled
  scrollbars, slide-in toast, and a proper welcome hero / empty state.
- Per-machine installer: mdpeek now installs to `C:\Program Files\mdpeek\`
  (like VS Code) with a machine-wide Start Menu shortcut.
- `releases/` folder: `npm run tauri:build` copies the installer + portable
  binary into a clean top-level location.
- Project files: `.gitattributes`, `.editorconfig`, `CHANGELOG.md`,
  `CONTRIBUTING.md`, `LICENSE`.

### Changed
- Inline SVG icons replace text buttons (Open, Save, Edit, Theme).
- Theme toggle now swaps a sun/moon icon; smooth color transitions on switch.
- Refined markdown typography: better headings, accent-colored blockquotes,
  bordered code blocks, striped tables.

### Removed
- iOS and Android icon assets (35 files) — this is a Windows desktop app.
- Scaffolded `.vscode/extensions.json`.

## [0.0.1] - 2026-06-30

### Added
- Initial release.
- GitHub-flavored Markdown rendering (marked) with XSS sanitization (DOMPurify).
- Syntax-highlighted code blocks (highlight.js).
- Math rendering via KaTeX (`$inline$` and `$$block$$`).
- Mermaid diagram rendering (```` ```mermaid ```` fences).
- View mode with auto-generated table of contents.
- Edit mode with split-pane live preview (debounced).
- Live reload when the open file changes on disk (notify watcher).
- Drag-and-drop a `.md` file to open it.
- Light / dark theme.
- Keyboard shortcuts: `Ctrl+O` open, `Ctrl+S` save, `Ctrl+E` toggle edit.
- NSIS Windows installer (~3.2 MB).
- Unit tests for the renderer pipeline (10 passing).

[Unreleased]: https://github.com/sanketpatel32/mdpeek/compare/v0.0.2...HEAD
[0.0.2]: https://github.com/sanketpatel32/mdpeek/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/sanketpatel32/mdpeek/releases/tag/v0.0.1
