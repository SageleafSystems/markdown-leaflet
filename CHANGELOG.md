# Changelog

All notable changes to this project are listed here, generated from the git log.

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

