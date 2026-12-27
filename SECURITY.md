# Security policy

This project is in early alpha. There is no supported release series yet.

For a suspected vulnerability, use GitHub's **Report a vulnerability** link on the repository's Security tab to send a private report. Include affected versions or commits, reproduction steps, and impact. If private reporting is unavailable, open an issue requesting a private contact route without disclosing the vulnerability details.

Please avoid posting exploit details in a public issue before maintainers have had a chance to review them. Response times are best effort while this is a small project.

## Known advisories

### [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724): `zbus` D-Bus denial of service

- **Affects:** Linux and other systems using D-Bus. Not macOS or Windows.
- **Effect:** a local peer able to send D-Bus messages to the app can cut off its bus connection, so it may stop following system theme changes until restarted.
- **Status:** not fixed. The fix is in `zbus` 6.9.0, but `dark-light` and `mundy` (via `iced_winit`) still require `zbus` 5. Upgrade deferred until both accept it (tracked as STORY-079).
