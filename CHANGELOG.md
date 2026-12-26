# Changelog

All notable changes to this project are listed here, generated from the git log.

## v0.1.0-alpha.11 - 2026-12-26

### Features

- **nav:** List and preview image files in the folder nav (STORY-054) (#58) ([2edf12d](https://github.com/SageleafSystems/markdown-leaflet/commit/2edf12dc22d25510fcc562a054c55501f2de5bbd))
- **preview:** Optional frontmatter header and line numbers (#60) ([e1efe97](https://github.com/SageleafSystems/markdown-leaflet/commit/e1efe9768d1eaecd504c9f90968a1495cfad7d13))
- **edit:** Line numbers and shared layout on the editing surface (STORY-072.07) (#62) ([7ccf445](https://github.com/SageleafSystems/markdown-leaflet/commit/7ccf4453f81eb3ce979161a664bcffc5c4d2eaf6))
- **preview:** "Copy Image" for images and rendered diagrams (STORY-073) (#64) ([9290d29](https://github.com/SageleafSystems/markdown-leaflet/commit/9290d29dc94d75e0479f71efef0077cb9dbc260d))
- **nav:** Drag-and-drop move/copy of files and folders (STORY-074) (#66) ([a773cd1](https://github.com/SageleafSystems/markdown-leaflet/commit/a773cd193153e73bfae004b4fd1367eb68334d37))
- **nav:** Drag-ghost preview + hover-to-expand during nav drag-and-drop (STORY-075) (#67) ([eb1a7ea](https://github.com/SageleafSystems/markdown-leaflet/commit/eb1a7ea0f8c7bf40575fb7ad4b9740220104decf))

### Fixes

- **ui:** One focus model for every dialog (STORY-067) (#59) ([b9741dd](https://github.com/SageleafSystems/markdown-leaflet/commit/b9741dd6520caf37e990a508f39a8fad644dc0e8))
- **edit:** Match the editor to View Source and make Find work (#61) ([92d8e24](https://github.com/SageleafSystems/markdown-leaflet/commit/92d8e245fd855e7c39c8befbcaaad65a721132df))
- **ci:** Free disk space before building the macOS bundle (#65) ([07fdff7](https://github.com/SageleafSystems/markdown-leaflet/commit/07fdff7285e2d72ee079dc9db76dbd9706de54c1))
## v0.1.0-alpha.10 - 2026-12-23

### Features

- **nav:** Keep the sidebar view on Recent picks, show the workspace path (#56) ([16ed8da](https://github.com/SageleafSystems/markdown-leaflet/commit/16ed8da002b9f280d22c0175c9a8d79bb992dce5))
## v0.1.0-alpha.9 - 2026-12-23

### Features

- **layout:** Open the window wide enough for both gutters (#53) ([8dffc65](https://github.com/SageleafSystems/markdown-leaflet/commit/8dffc65d1eb8097bbd75f233f8f2c72f9d8d3853))
- **recent:** Group Recent by workspace, warn before switching, reveal in Files (#55) ([c56ed77](https://github.com/SageleafSystems/markdown-leaflet/commit/c56ed77674566957978f3848fdedf90ecf7b8089))

### Fixes

- **toolbar:** Cap focused search growth, elide the title instead (#54) ([51e2d73](https://github.com/SageleafSystems/markdown-leaflet/commit/51e2d73bd98a04ac79d2194f210e09f2233afbf5))
## v0.1.0-alpha.8 - 2026-12-22

### Features

- **nav:** Navigate Recent entries with the keyboard (#45) ([4e442f9](https://github.com/SageleafSystems/markdown-leaflet/commit/4e442f9bb9e6f1389e298f451592d9f7427d691a))
- **preview:** Add focused reading and native fullscreen (#51) ([1b305f1](https://github.com/SageleafSystems/markdown-leaflet/commit/1b305f16a0cd6ce56b97eef57f23cd37d7ea7d7b))
- **nav:** Reassign Page keys for preview and gutters (#52) ([13b246c](https://github.com/SageleafSystems/markdown-leaflet/commit/13b246cf894270695990b26abea9d85f7d223a07))

### Fixes

- **edit:** Guard dirty edits during navigation and exit (#44) ([dd3c9de](https://github.com/SageleafSystems/markdown-leaflet/commit/dd3c9de8050b2f30e9970508b9f14c255d6e4be8))
- **nav:** Show Files when folder search starts from Recent (#47) ([c466966](https://github.com/SageleafSystems/markdown-leaflet/commit/c4669663f0a18986e92bcee40e56405576c41925))
- **edit:** Let search and Find handle Escape first ([6fcd28f](https://github.com/SageleafSystems/markdown-leaflet/commit/6fcd28f7725e87df3435874d21414a7487f3d3d5))
- **menu:** Contain keyboard shortcuts while menus are open (#50) ([1d0c31a](https://github.com/SageleafSystems/markdown-leaflet/commit/1d0c31a64f21374d63567f73f8f4e3475cca9e91))
## v0.1.0-alpha.7 - 2026-12-14

### Features

- **release:** Publish Windows executable archive (#37) ([aa5ad43](https://github.com/SageleafSystems/markdown-leaflet/commit/aa5ad43e4c14b3537836e657cd171f74abd360be))

### Fixes

- **release:** Preview Windows build changelog entry (#38) ([6410981](https://github.com/SageleafSystems/markdown-leaflet/commit/64109812f6104453dc5e0ae290b55e8792a5a03c))
- **release:** Update Cargo version portably (#39) ([18222fa](https://github.com/SageleafSystems/markdown-leaflet/commit/18222fa524c9a5870968c0007d713d3d23647bb0))
- **release:** Clear cached Windows bundle output (#40) ([2346bd4](https://github.com/SageleafSystems/markdown-leaflet/commit/2346bd4bb0b1628a661b18bbaf70ddd6e54754f8))
## v0.1.0-alpha.5 - 2026-12-13

### Features

- Exclude-patterns dialog and content search (#125, #33) (#20) ([32bab3e](https://github.com/SageleafSystems/markdown-leaflet/commit/32bab3e8a7666f64330b66ffe8a0416be71b1b28))
- **ui:** Git status footer + actions menu, layout/design iteration, auto-refresh (TASK-014) (#21) ([b4f3f46](https://github.com/SageleafSystems/markdown-leaflet/commit/b4f3f46e1ab14ff73334d11c73efc6f9b45481d1))
- **search:** Highlight content-search matches in the open document (TASK-038) (#22) ([6b391d1](https://github.com/SageleafSystems/markdown-leaflet/commit/6b391d18e297f20d1636ff7c72f0a1a727d0922d))
- **dx:** Instrument remaining subsystems and add size-based log rotation (TASK-008) (#27) ([cee0c06](https://github.com/SageleafSystems/markdown-leaflet/commit/cee0c069f632de382b8cae2b8a4a8d10d58854d8))
- **print:** Export the current document to PDF and hand it to the OS (TASK-023) (#30) ([9f726a4](https://github.com/SageleafSystems/markdown-leaflet/commit/9f726a48d198bf7116b574d2aceb90aac0af16a3))
- **scripts:** Add headless screenshot capture for agent use (#33) ([22eb022](https://github.com/SageleafSystems/markdown-leaflet/commit/22eb02203d2aa6131d7582010bc8e4daa9542ed1))
- **theme:** Unify light and dark themes and polish menus (#34) ([342f9b8](https://github.com/SageleafSystems/markdown-leaflet/commit/342f9b8ed5c5e24bae84a17317c9ff4b6b8589f3))

### Fixes

- **scripts:** Push release tags to origin only, not nonexistent github remote ([655d85b](https://github.com/SageleafSystems/markdown-leaflet/commit/655d85be4b1a3c7a3fcc774f3ea6693ebb29d908))
- **preview:** Enable remote image fetch on macOS and Windows (TASK-009) (#23) ([b1372f8](https://github.com/SageleafSystems/markdown-leaflet/commit/b1372f8497fe497625db336b561cad4643aadcdd))
- **deps:** Bump serde_json to 1.0.157, resolving RUSTSEC-2026-0649/0650 (TASK-042) (#24) ([dcc6049](https://github.com/SageleafSystems/markdown-leaflet/commit/dcc6049ebae36d5a98b84d4266baf2711c286212))
- **test:** Canonicalize the worktree-toplevel test's expected path for macOS (TASK-043) (#25) ([bc612f8](https://github.com/SageleafSystems/markdown-leaflet/commit/bc612f818c4784c61990d9087e4fc49e45d70f27))
- **test:** Isolate per-test Config paths by worker thread, not one shared file (TASK-044) (#26) ([7dfa271](https://github.com/SageleafSystems/markdown-leaflet/commit/7dfa271cbe53179aa0785c3dd8d4eb8dd6937210))
## v0.1.0-alpha.4 - 2026-12-04

### Features

- **plugins:** Add plugin architecture and .xit file support - #11⁠ (#13) ([23c9ee4](https://github.com/SageleafSystems/markdown-leaflet/commit/23c9ee47db73c291f4faeeced629b05302d847fc))

### Fixes

- **ui:** Minimap gap, scroll-position memory, blank-line/blank-space selection (#15) ([ac38f4e](https://github.com/SageleafSystems/markdown-leaflet/commit/ac38f4eef99871b77893fe6330f854f5a05fb019))
- **ui:** Remove left padding on folder-less file lists, fix scrollbar edge clip (#17) ([2418fc2](https://github.com/SageleafSystems/markdown-leaflet/commit/2418fc20a97d9f67c64910feb3521a684d71dc8f))
- **themes:** Match code block background to the app's own appearance (#18) ([624d466](https://github.com/SageleafSystems/markdown-leaflet/commit/624d466797e87660b85ed4d67b131e9245734654))
- **ui:toasts:** Make the notification toast stand out from the background (#19) ([8289235](https://github.com/SageleafSystems/markdown-leaflet/commit/8289235fdc096854c60568b8f446fafb98c05ca5))

### Ci

- Enforce Conventional Commits in PR titles ([9cd10b5](https://github.com/SageleafSystems/markdown-leaflet/commit/9cd10b53291dc7f400da6b564dc8999b5cff8b15))
## v0.1.0-alpha.3 - 2026-11-29

### Features

- Gutter resize interaction ([8c13050](https://github.com/SageleafSystems/markdown-leaflet/commit/8c130501c00f1d519a5ab4cf049bb36d801da3df))
- **preview:** Text selection/copy, context menus, nav history ([d9f30f1](https://github.com/SageleafSystems/markdown-leaflet/commit/d9f30f19afa056b6479377751b89626773addea4))
- Centralize keybindings, toolbar/nav features, gutter slide animation ([94ff8b1](https://github.com/SageleafSystems/markdown-leaflet/commit/94ff8b17cb223652ce56aadeca969034506c3755))
- **inspector,minimap:** Add details panel and minimap; security audit fixes ([05aaa5b](https://github.com/SageleafSystems/markdown-leaflet/commit/05aaa5b6ee5a89b5c407256ee47c9a5e0c732fa8))
- **macos:** App bundle, Finder integration; handle external links; async folder open ([0094d20](https://github.com/SageleafSystems/markdown-leaflet/commit/0094d2078d748488bbffa27ef0c7dff26248258a))
- YAML frontmatter, task-list checkboxes, toolbar/nav fixes ([f68e932](https://github.com/SageleafSystems/markdown-leaflet/commit/f68e93294251f0b8eb8c5c887251fb095fcafc45))
- View-source toggle, .txt support, dialog/zoom polish, Linux AppImage packaging ([fa4915c](https://github.com/SageleafSystems/markdown-leaflet/commit/fa4915cc8f25022e0feef54249b388bfcfe004c2))
- **theme,details:** New palettes, redesign details panel as mason-style cards ([be01786](https://github.com/SageleafSystems/markdown-leaflet/commit/be01786b48e27b99ddd057dd5d0531599fcad119))
- **welcome:** Recent panel; release chores and test-fixture cleanup ([042f008](https://github.com/SageleafSystems/markdown-leaflet/commit/042f008acb190d89553f511f2dab5789620c4fb8))
- **edit:** Add an edit mode for .md and .txt files ([0651a4d](https://github.com/SageleafSystems/markdown-leaflet/commit/0651a4dc6255e51c996552b3bdcb04439fcec6d2))
- Tab focus cycling, structured logging, menu/toolbar fixes, syntax-colored editor ([033adc6](https://github.com/SageleafSystems/markdown-leaflet/commit/033adc6d42d541617879fc781205ac4164791042))

### Fixes

- **preview:** Search/match fixes; split long functions; opt-in remote images ([ccfa761](https://github.com/SageleafSystems/markdown-leaflet/commit/ccfa76165b3d1c8a7e61965594aec6c05606fbbe))
- Filenav/preview fixes; feat(cli): --new-window, --config-path, --theme flags ([2b5d893](https://github.com/SageleafSystems/markdown-leaflet/commit/2b5d893c7e492aaa4ebc34ace914235b97de8032))
- **release:** Handle semver pre-release suffixes in .deb/.rpm version strings ([8a8e19a](https://github.com/SageleafSystems/markdown-leaflet/commit/8a8e19a08ded4f422778678995359e01901fd750))
- **logging:** Quiet iced_winit's window-attributes dump, not winit's (#131) ([bd38996](https://github.com/SageleafSystems/markdown-leaflet/commit/bd38996d578ce0c46a5bdd18f4b64f5da53895ec))

