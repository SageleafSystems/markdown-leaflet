---
id: TASK-013
title: 'feat(app): add auto-update notification dialog (gitea #81)'
status: To Do
assignee: []
created_date: '2026-12-02T12:31:50Z'
updated_date: '2026-12-02T16:57:26Z'
labels:
  - Kind/Feature
  - Priority/Medium
dependencies: []
type: feature
ordinal: 13000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#81.

## Screenshots
Example
<img width="580" alt="image" src="attachments/593213ea-ea09-4792-99d1-85b5294b35d5">

Mockup
![image](/attachments/e0049ea4-27ee-4ed4-bafa-d04d1306a3f5)

# **feat(app): Add automatic update checks and version notification dialog #81**

**Project:** Markdown Leaflet\
**Type:** Feature / Application Lifecycle\
**Priority:** High\
**Scope:** Version discovery, update notifications, release notes, downloads, installation, and user preferences

## **1. Overview**

Markdown Leaflet should automatically check for new application releases and notify users when an update is available.

The experience should feel native, unobtrusive, and trustworthy. Users should be informed about new versions, understand what has changed, and have a straightforward way to update the application without manually visiting GitHub or downloading release artifacts.

The supplied screenshot of Markdown Preview is the primary UX reference.

The update dialog should provide:

- Current installed version and latest available version.
- A short summary of the release.
- Scrollable release notes with clickable links to relevant GitHub issues and pull requests.
- Clear actions to install, postpone, or skip a release.
- An opt-in preference for automatically downloading and installing future updates.
- Consistent behavior across supported platforms and installation methods.

**Primary goal:** Make it easy for users to stay current without interrupting their work.

## **2. User experience**

### **2.1 Update notification dialog**

The dialog should follow the visual hierarchy demonstrated in the reference screenshot.

## **A new version of Markdown Leaflet is available!**

Markdown Leaflet 0.0.73 is now available. You have 0.0.72. Would you like to update now?

Markdown Leaflet 0.0.73 introduces favorite folders, new translations, and improvements to document loading.

**Added**

- Favorite folders in the file navigator.
- Additional language support.

**Improved**

\- Loading feedback for larger documents.

Illustrative release notes based on the reference design, not an actual Markdown Leaflet release.

Automatically download and install updates in the future

Skip This Version

Remind Me LaterInstall Update

Interactive UX concept. Buttons explore specification details; they do not install software or save settings.

The production dialog should use the application's existing theme, typography, spacing, accent color, and modal infrastructure.

Do not introduce an unrelated visual design system.

### **2.2 Dialog behavior**

The dialog should appear only when a newer eligible version is available.

It should not interrupt active editing, file saves, or other critical operations.

Recommended behavior:

1. Application starts normally.
2. A background update check runs after startup.
3. If a newer version is found, the application evaluates the user's update preferences.
4. If the release is eligible for notification, the dialog appears after the main window is ready.
5. The user chooses to install, postpone, or skip.

If the application is already displaying another modal, queue the notification until the existing modal closes.

The dialog must remain responsive while release notes are rendered or downloads are prepared.

## **3. Update actions**

| Action                | Behavior                                                |
| --------------------- | ------------------------------------------------------- |
| **Install Update**    | Begin the supported download and installation workflow  |
| **Remind Me Later**   | Dismiss and schedule another notification               |
| **Skip This Version** | Suppress future prompts for that specific version       |
| **Automatic updates** | Save the user's preference for future eligible releases |

### **3.1 Install Update**

Clicking Install Update should begin the update workflow without blocking the UI.

Show meaningful progress during download and installation preparation.

The application should never terminate before the update has been downloaded and verified.

If installation requires a restart, present a clear restart action.

### **3.2 Remind Me Later**

Dismiss the dialog without changing the user's skipped-version setting.

Recommended reminder interval: **24 hours**, configurable internally.

Do not show the same notification repeatedly during a single application session.

A manual update check should override the reminder delay.

### **3.3 Skip This Version**

Persist the skipped version in application settings.

Example:

```
[updates]
skipped_version = "0.0.73"
```

A later version, such as `0.0.74`, should still trigger a notification.

Manual update checks should show skipped versions if they are still the latest available.

## **4. Release discovery**

### **4.1 Release source**

Use GitHub Releases as the initial source of truth, assuming Markdown Leaflet publishes official builds there.

Suggested endpoint:

```
GET https://api.github.com/repos/<owner>/<repo>/releases/latest
```

The repository owner and name must come from the actual project configuration, not be hardcoded from this example.

For prerelease channels, use an appropriate release-listing endpoint rather than `/latest`.

### **4.2 Version comparison**

Use semantic version comparison rather than comparing version strings lexicographically.

For example:

```
0.0.9 < 0.0.10
0.1.0 > 0.0.99
1.0.0-beta.2 < 1.0.0
```

Use the Rust `semver` crate.

A release is eligible only when:

- Its version is newer than the installed version.
- It belongs to the selected release channel.
- It is compatible with the current platform and architecture.
- A supported installation or download path exists.

Do not offer an automatic install when the release has no compatible artifact.

### **4.3 Release channels**

Initial support:

| Channel    | Behavior                                                        |
| ---------- | --------------------------------------------------------------- |
| Stable     | Default. Only production releases                               |
| Prerelease | Optional future feature for alpha, beta, and release candidates |

Channel selection may be deferred, but the architecture should not assume all releases are stable.

## **5. Release notes**

Release notes should come directly from the corresponding GitHub Release.

Support a concise summary and a detailed changelog.

The dialog should display:

- Version number.
- Release headline or summary.
- Sections such as Added, Changed, Fixed, and Removed when present.
- Clickable issue and pull request links.
- A link to view the full release on GitHub.

Markdown rendering should reuse the application's existing Markdown renderer where practical.

Release notes must be treated as untrusted remote content. Sanitize HTML, prevent executable content, and restrict link handling to safe external navigation.

Long release notes should scroll within a bounded area without making the entire dialog exceed the available screen.

## **6. Update lifecycle and state machine**

Use explicit states rather than a collection of loosely related boolean flags.

```
enum UpdateState {
    Idle,
    Checking,
    UpToDate,
    Available(UpdateInfo),
    Downloading {
        version: Version,
        downloaded: u64,
        total: Option<u64>,
    },
    Verifying,
    ReadyToInstall(UpdateInfo),
    Installing,
    RestartRequired,
    Failed(UpdateError),
}
```

`UpdateInfo` should include the version, release metadata, selected artifact, release notes, and verification information.

The lifecycle should be:

\#chatgpt-mermaid-\_r_1rb\_{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,Segoe UI,Helvetica,Apple Color Emoji,Arial,sans-serif,Segoe UI Emoji,Segoe UI Symbol;font-size:16px;fill:rgb(237, 237, 237);}@keyframes edge-animation-frame{from{stroke-dashoffset:0;}}@keyframes dash{to{stroke-dashoffset:0;}}#chatgpt-mermaid-\_r_1rb\_ .edge-animation-slow{stroke-dasharray:9,5!important;stroke-dashoffset:900;animation:dash 50s linear infinite;stroke-linecap:round;}#chatgpt-mermaid-\_r_1rb\_ .edge-animation-fast{stroke-dasharray:9,5!important;stroke-dashoffset:900;animation:dash 20s linear infinite;stroke-linecap:round;}#chatgpt-mermaid-\_r_1rb\_ .error-icon{fill:rgb(48, 48, 48);}#chatgpt-mermaid-\_r_1rb\_ .error-text{fill:rgb(237, 237, 237);stroke:rgb(237, 237, 237);}#chatgpt-mermaid-\_r_1rb\_ .edge-thickness-normal{stroke-width:1px;}#chatgpt-mermaid-\_r_1rb\_ .edge-thickness-thick{stroke-width:3.5px;}#chatgpt-mermaid-\_r_1rb\_ .edge-pattern-solid{stroke-dasharray:0;}#chatgpt-mermaid-\_r_1rb\_ .edge-thickness-invisible{stroke-width:0;fill:none;}#chatgpt-mermaid-\_r_1rb\_ .edge-pattern-dashed{stroke-dasharray:3;}#chatgpt-mermaid-\_r_1rb\_ .edge-pattern-dotted{stroke-dasharray:2;}#chatgpt-mermaid-\_r_1rb\_ .marker{fill:rgb(175, 175, 175);stroke:rgb(175, 175, 175);}#chatgpt-mermaid-\_r_1rb\_ .marker.cross{stroke:rgb(175, 175, 175);}#chatgpt-mermaid-\_r_1rb\_ svg{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,Segoe UI,Helvetica,Apple Color Emoji,Arial,sans-serif,Segoe UI Emoji,Segoe UI Symbol;font-size:16px;}#chatgpt-mermaid-\_r_1rb\_ p{margin:0;}#chatgpt-mermaid-\_r_1rb\_ .label{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,Segoe UI,Helvetica,Apple Color Emoji,Arial,sans-serif,Segoe UI Emoji,Segoe UI Symbol;color:rgb(237, 237, 237);}#chatgpt-mermaid-\_r_1rb\_ .cluster-label text{fill:rgb(237, 237, 237);}#chatgpt-mermaid-\_r_1rb\_ .cluster-label span{color:rgb(237, 237, 237);}#chatgpt-mermaid-\_r_1rb\_ .cluster-label span p{background-color:transparent;}#chatgpt-mermaid-\_r_1rb\_ .label text,#chatgpt-mermaid-\_r_1rb\_ span{fill:rgb(237, 237, 237);color:rgb(237, 237, 237);}#chatgpt-mermaid-\_r_1rb\_ .node rect,#chatgpt-mermaid-\_r_1rb\_ .node circle,#chatgpt-mermaid-\_r_1rb\_ .node ellipse,#chatgpt-mermaid-\_r_1rb\_ .node polygon,#chatgpt-mermaid-\_r_1rb\_ .node path{fill:rgb(9, 23, 44);stroke:rgb(31, 78, 148);stroke-width:1px;}#chatgpt-mermaid-\_r_1rb\_ .rough-node .label text,#chatgpt-mermaid-\_r_1rb\_ .node .label text,#chatgpt-mermaid-\_r_1rb\_ .image-shape .label,#chatgpt-mermaid-\_r_1rb\_ .icon-shape .label{text-anchor:middle;}#chatgpt-mermaid-\_r_1rb\_ .node .katex path{fill:#000;stroke:#000;stroke-width:1px;}#chatgpt-mermaid-\_r_1rb\_ .rough-node .label,#chatgpt-mermaid-\_r_1rb\_ .node .label,#chatgpt-mermaid-\_r_1rb\_ .image-shape .label,#chatgpt-mermaid-\_r_1rb\_ .icon-shape .label{text-align:center;}#chatgpt-mermaid-\_r_1rb\_ .node.clickable{cursor:pointer;}#chatgpt-mermaid-\_r_1rb\_ .root .anchor path{fill:rgb(175, 175, 175)!important;stroke-width:0;stroke:rgb(175, 175, 175);}#chatgpt-mermaid-\_r_1rb\_ .arrowheadPath{fill:rgb(175, 175, 175);}#chatgpt-mermaid-\_r_1rb\_ .edgePath .path{stroke:rgb(175, 175, 175);stroke-width:1px;}#chatgpt-mermaid-\_r_1rb\_ .flowchart-link{stroke:rgb(175, 175, 175);fill:none;}#chatgpt-mermaid-\_r_1rb\_ .edgeLabel{background-color:rgb(0, 0, 0);text-align:center;}#chatgpt-mermaid-\_r_1rb\_ .edgeLabel p{background-color:rgb(0, 0, 0);}#chatgpt-mermaid-\_r_1rb\_ .edgeLabel rect{opacity:0.5;background-color:rgb(0, 0, 0);fill:rgb(0, 0, 0);}#chatgpt-mermaid-\_r_1rb\_ .labelBkg{background-color:rgba(0, 0, 0, 0.5);}#chatgpt-mermaid-\_r_1rb\_ .cluster rect{fill:rgb(48, 48, 48);stroke:rgba(255, 255, 255, 0.15);stroke-width:1px;}#chatgpt-mermaid-\_r_1rb\_ .cluster text{fill:rgb(237, 237, 237);}#chatgpt-mermaid-\_r_1rb\_ .cluster span{color:rgb(237, 237, 237);}#chatgpt-mermaid-\_r_1rb\_ div.mermaidTooltip{position:absolute;text-align:center;max-width:200px;padding:2px;font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,Segoe UI,Helvetica,Apple Color Emoji,Arial,sans-serif,Segoe UI Emoji,Segoe UI Symbol;font-size:12px;background:rgb(48, 48, 48);border:1px solid rgba(255, 255, 255, 0.15);border-radius:2px;pointer-events:none;z-index:100;}#chatgpt-mermaid-\_r_1rb\_ .flowchartTitleText{text-anchor:middle;font-size:18px;fill:rgb(237, 237, 237);}#chatgpt-mermaid-\_r_1rb\_ rect.text{fill:none;stroke-width:0;}#chatgpt-mermaid-\_r_1rb\_ .icon-shape,#chatgpt-mermaid-\_r_1rb\_ .image-shape{background-color:rgb(0, 0, 0);text-align:center;}#chatgpt-mermaid-\_r_1rb\_ .icon-shape p,#chatgpt-mermaid-\_r_1rb\_ .image-shape p{background-color:rgb(0, 0, 0);padding:2px;}#chatgpt-mermaid-\_r_1rb\_ .icon-shape .label rect,#chatgpt-mermaid-\_r_1rb\_ .image-shape .label rect{opacity:0.5;background-color:rgb(0, 0, 0);fill:rgb(0, 0, 0);}#chatgpt-mermaid-\_r_1rb\_ .label-icon{display:inline-block;height:1em;overflow:visible;vertical-align:-0.125em;}#chatgpt-mermaid-\_r_1rb\_ .node .label-icon path{fill:currentColor;stroke:revert;stroke-width:revert;}#chatgpt-mermaid-\_r_1rb\_ .node .neo-node{stroke:rgb(31, 78, 148);}#chatgpt-mermaid-\_r_1rb\_ [data-look="neo"].node rect,#chatgpt-mermaid-\_r_1rb\_ [data-look="neo"].cluster rect,#chatgpt-mermaid-\_r_1rb\_ [data-look="neo"].node polygon{stroke:url(#chatgpt-mermaid-\_r_1rb\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_1rb\_ [data-look="neo"].swimlane.cluster rect{filter:none;}#chatgpt-mermaid-\_r_1rb\_ [data-look="neo"].node path{stroke:url(#chatgpt-mermaid-\_r_1rb\_-gradient);stroke-width:1px;}#chatgpt-mermaid-\_r_1rb\_ [data-look="neo"].node .outer-path{filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_1rb\_ [data-look="neo"].node .neo-line path{stroke:rgb(31, 78, 148);filter:none;}#chatgpt-mermaid-\_r_1rb\_ [data-look="neo"].node circle{stroke:url(#chatgpt-mermaid-\_r_1rb\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_1rb\_ [data-look="neo"].node circle .state-start{fill:#000000;}#chatgpt-mermaid-\_r_1rb\_ [data-look="neo"].icon-shape .icon{fill:url(#chatgpt-mermaid-\_r_1rb\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_1rb\_ [data-look="neo"].icon-shape .icon-neo path{stroke:url(#chatgpt-mermaid-\_r_1rb\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_1rb\_ .node text{font-size:14px;font-weight:600;letter-spacing:normal;fill:rgb(153, 206, 255);}#chatgpt-mermaid-\_r_1rb\_ .edgeLabels text{font-size:13px;font-weight:600;letter-spacing:-0.08px;fill:rgb(153, 206, 255);}#chatgpt-mermaid-\_r_1rb\_ .node tspan[font-weight="normal"],#chatgpt-mermaid-\_r_1rb\_ .edgeLabels tspan[font-weight="normal"]{font-weight:600;}#chatgpt-mermaid-\_r_1rb\_ .edgeLabel .label rect{opacity:1;rx:13px;ry:13px;fill:rgb(0, 14, 26);stroke:rgb(26, 62, 95);stroke-width:1px;}#chatgpt-mermaid-\_r_1rb\_ .node rect,#chatgpt-mermaid-\_r_1rb\_ .node circle,#chatgpt-mermaid-\_r_1rb\_ .node ellipse,#chatgpt-mermaid-\_r_1rb\_ .node polygon,#chatgpt-mermaid-\_r_1rb\_ .node path{fill:rgb(0, 40, 77);stroke:rgba(255, 255, 255, 0.1);stroke-width:1px;}#chatgpt-mermaid-\_r_1rb\_ .node rect{rx:16px;ry:16px;}#chatgpt-mermaid-\_r_1rb\_ .mermaid-decision .label-container{fill:rgb(0, 14, 26);stroke:rgb(26, 62, 95);stroke-dasharray:2px,2px;}#chatgpt-mermaid-\_r_1rb\_ .edgePaths .flowchart-link{stroke:rgb(175, 175, 175);stroke-width:1px;stroke-linecap:round;stroke-linejoin:round;}#chatgpt-mermaid-\_r_1rb\_ .marker{fill:rgb(175, 175, 175);stroke:rgb(175, 175, 175);}#chatgpt-mermaid-\_r_1rb\_ :root{--mermaid-font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,Segoe UI,Helvetica,Apple Color Emoji,Arial,sans-serif,Segoe UI Emoji,Segoe UI Symbol;}Application startsBackground update checkNew eligible version?Continue normallySkipped or deferred?Show update dialogUser actionPersist skipped versionPersist reminder timeDownload artifactVerify artifactVerification passed?Report failurePrepare installationRestart or installNoYesYesNoSkipLaterInstallNoYes

All asynchronous operations must be cancellable where practical and must not block the Iced event loop.

## **7. Download and installation**

This is the most important engineering boundary in the feature.

**Update discovery and update installation should be separate services.**

The application should not assume every installation can be updated by replacing its executable.

### **7.1 Platform strategies**

| Platform/package     | Recommended approach                                        |
| -------------------- | ----------------------------------------------------------- |
| macOS `.app`         | Verified replacement through a dedicated updater/helper     |
| Windows installer    | Launch a verified installer or updater process              |
| Linux AppImage       | AppImage-compatible updater, if implemented                 |
| Linux `.tar.gz`      | Offer verified download and installation guidance initially |
| Linux distro package | Defer to the system package manager                         |
| Development build    | Disable automatic self-installation                         |

For Linux packages managed by `apt`, `dnf`, Flatpak, or another external manager, the application must not overwrite managed files.

Where direct installation is unsupported, replace **Install Update** with **Download Update** or **View Release**.

### **7.2 Verification**

Every downloaded artifact must be verified before installation.

Minimum requirements:

- HTTPS transport.
- SHA-256 checksum verification against trusted release metadata.
- Platform-specific signature verification where supported.
- Correct architecture and package format.
- No execution of unverified downloads.

A checksum obtained from the same compromised source as the binary is not sufficient to establish authenticity on its own. Prefer signed release manifests or platform-native code signing with a trusted signing identity.

### **7.3 Recovery**

A failed download must leave the installed application unchanged.

A failed installation must provide a recovery path, ideally restoring the previous working version where the installation strategy supports it.

Never delete or overwrite the working executable before the replacement is verified and safely staged.

## **8. Automatic update preferences**

Suggested persisted configuration:

```
[updates]
enabled = true
check_on_startup = true
check_interval_hours = 24
automatic_download = false
automatic_install = false
skipped_version = ""
remind_after = ""
channel = "stable"
```

The dialog's checkbox should be mapped to explicit behavior.

**Important distinction:** Downloading an update automatically and installing it automatically are different permissions.

For the first release, I recommend keeping the checkbox wording from the screenshot but defining its behavior carefully: automatic installation should only be enabled on platforms where a verified, reliable, user-authorized update mechanism exists.

Where automatic installation is unavailable, offer an automatic-download preference instead.

Users should also be able to change these settings later through the application settings interface.

## **9. Settings integration**

Add an **Updates** section under Settings → General, or the nearest existing settings category.

Recommended controls:

- Automatically check for updates.
- Automatically download updates.
- Automatically install updates, where supported.
- Check for Updates button.
- Last checked timestamp.
- Current installed version.
- Release channel, when prerelease support is added.

A manual check should provide visible feedback, including when the application is already up to date.

## **10. Rust and Iced architecture**

Suggested modules, adapted to the existing repository:

```
src/
  update/
    mod.rs
    config.rs
    discovery.rs
    release.rs
    version.rs
    download.rs
    verify.rs
    installer.rs
    platform/
      linux.rs
      macos.rs
      windows.rs

  ui/
    dialogs/
      update_available.rs
      update_progress.rs
```

### **10.1 Core types**

```
struct UpdateInfo {
    version: Version,
    title: String,
    release_notes: String,
    release_url: Url,
    published_at: DateTime<Utc>,
    artifact: Option<ReleaseArtifact>,
}

struct ReleaseArtifact {
    name: String,
    download_url: Url,
    size: Option<u64>,
    sha256: Option<String>,
    platform: Platform,
    architecture: Architecture,
    package_type: PackageType,
}

enum UpdateMessage {
    CheckRequested,
    CheckCompleted(Result<Option<UpdateInfo>, UpdateError>),
    InstallRequested,
    DownloadProgress { downloaded: u64, total: Option<u64> },
    DownloadCompleted(Result<PathBuf, UpdateError>),
    VerificationCompleted(Result<(), UpdateError>),
    InstallCompleted(Result<InstallOutcome, UpdateError>),
    RemindLater,
    SkipVersion,
    Dismiss,
}
```

The concrete types should align with existing project conventions and dependencies.

### **10.2 Iced integration**

Use Iced tasks for network requests and update discovery.

Use subscriptions or a channel-backed task for progress events during downloads.

The application's update function should translate update messages into state transitions and commands/tasks.

The dialog view should be derived entirely from application state.

Avoid starting network requests directly from view-rendering functions.

### **10.3 Integration with logging (#DX)**

The logging feature previously specified should instrument the update lifecycle.

Example:

```
16:40:02 INFO  [update] Checking for updates
16:40:03 INFO  [update] Version 0.0.73 available
16:40:08 INFO  [update] Download started
16:40:12 DEBUG [update] Download progress: 45%
16:40:17 INFO  [update] Download verified
16:40:18 INFO  [update] Update ready to install
```

Network failures should be recoverable and should not generate repeated noisy warnings.

## **11. Scheduling and network behavior**

Perform the first automatic check after the main window is initialized.

Recommended policy:

- Check at most once every 24 hours during normal use.
- Apply a short network timeout.
- Use exponential backoff for transient failures.
- Do not retry indefinitely.
- Respect offline operation.
- Never prevent the application from launching because an update service is unavailable.

Use the cached last-check timestamp to avoid unnecessary GitHub API requests.

The application should function fully without internet access.

## **12. Acceptance criteria**

**Acceptance checklist**

0 / 22

Discovery

Checks GitHub Releases asynchronously after application startup.

Correctly compares semantic versions.

Filters incompatible releases and artifacts.

Respects stable release eligibility.

UX

Displays the new and installed version numbers.

Renders readable, scrollable release notes.

Supports clickable release and issue links.

Respects the application's theme and modal behavior.

Does not interrupt active editing or critical operations.

Preferences

Remind Me Later suppresses prompts until the next eligible reminder.

Skip This Version persists across application restarts.

A newer version is not suppressed by an older skipped version.

Automatic update preferences persist across sessions.

Installation

Downloads are asynchronous and show progress.

Artifacts are verified before installation.

Unsupported installation types offer a download or release link.

Failed updates preserve the working application.

Restart requirements are communicated clearly.

Reliability

Offline startup continues without interruption.

Network failures are logged without excessive retries.

Manual update checks work independently of automatic reminders.

Linux, macOS, and Windows supported paths are tested.

Reset

## **13. Implementation milestones**

**Milestone 1: Release discovery and notification**

Implement version checking, GitHub release parsing, semantic version comparison, and the native update dialog.

Deliverable: Users are notified when a newer eligible version is available, with a link to the release.

**Milestone 2: Preferences and scheduling**

Add skip-version persistence, reminder scheduling, automatic-check settings, and manual update checks.

Deliverable: The notification experience is predictable and respects user choices.

**Milestone 3: Download and verification**

Implement platform-specific artifact selection, background downloads, progress reporting, checksum/signature verification, and error recovery.

Deliverable: Verified update artifacts can be safely downloaded.

**Milestone 4: Native installation**

Implement the supported updater/helper strategy for each installation format, including restart handling and recovery.

Deliverable: Supported installations can update without manual intervention.

**Milestone 5: Testing and documentation**

Add mocked release API tests, version comparison tests, persistence tests, installer integration tests, and manual platform verification.

Deliverable: A reliable update system that can ship with confidence.

## **14. Out of scope**

- Mandatory or forced updates.
- Silent installation without user authorization.
- Remote feature flags.
- Telemetry or user tracking.
- Delta/binary patch updates.
- A custom release hosting service.
- Automatic modification of system-managed Linux packages.

## **15. Definition of done**

Issue #81 is complete when Markdown Leaflet can discover a newer official release, notify the user through a native dialog, present meaningful release notes, respect skip and reminder preferences, and safely install or direct the user to a compatible update according to their platform and installation method.

The update system must remain optional, resilient to network failures, and incapable of corrupting an existing installation through an incomplete or unverified update.

## **Recommended delivery strategy**

I would divide this into two independently shippable phases.

**Phase A: Update awareness**

Ship discovery, release notes, the notification dialog, preferences, and a **Download Update** action.

This delivers immediate value with relatively little platform-specific risk.

**Phase B: Self-updating application**

Add verified downloads, native installers, restart coordination, and optional automatic installation.

This deserves its own engineering milestone because packaging and executable replacement differ substantially across platforms.

One additional UX improvement worth including: a small **Update Available** indicator in the application's existing footer or settings area. That gives users a persistent, nonintrusive way to return to an update they previously dismissed, without waiting for another notification.

**Agent handoff:** This specification is ready for implementation planning. The agent should first inspect the existing release workflow, supported packaging formats, Iced modal architecture, and application settings persistence. Those findings should determine which installation strategies can safely ship in the first release.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 When a newer version is available, the app shows an update notification dialog to the user
<!-- AC:END -->
