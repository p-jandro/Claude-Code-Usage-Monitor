# CodeZeno Four Profiles · Windows preview 2

Extract the entire archive. Exit earlier CodeZeno monitors. Run Install.ps1 in PowerShell to install under LocalAppData and create Start menu entries for the monitor and Codex Personal. No administrator access needed. If local script policy prevents installation, use the portable executable. The build is unsigned. No new runtime service, API or telemetry was added.

## Personal CLI and work Desktop

A normal Codex CLI can share authentication with desktop software. Do not log out or use plain codex login to change one side. This package provides an optional separate CLI process. It leaves the global environment and default Codex home alone. Open PowerShell in the extracted folder and use these commands.

~~~powershell
.\Codex-Personal.ps1 -Mode Status
.\Codex-Personal.ps1 -Mode Login
.\Codex-Personal.ps1
~~~

Only run Login when ready to authorize the personal subscription. The official CLI opens the sign-in flow. The launcher uses a per-process CODEX_HOME of ~/.zeno-profiles/Codex-Personal and the CLI file store. It refuses to overwrite an existing auth.json. Keep this directory private. The Start menu entry opens the personal CLI after sign-in. Plain codex still uses the original login. The launcher does not move history, credentials or settings.

On a new monitor install, open Settings and expand Codex Accounts. Keep the existing default file row for the existing subscription. Rename it according to the verified identity. Set the other row to Custom directory and enter ~/.zeno-profiles/Codex-Personal. Clear any file override. Move that row up and select it as default if desired. Refresh, compare with the official account usage page, and lock the identity. Never assign a desktop label solely because a file exists.

## Desktop subscription profiles

Where no independent source is available, authorize an isolated CLI profile for the same subscription as Desktop. These commands are optional. Run each block in a fresh PowerShell window and close it afterwards. Skip a block if the subscription is already represented by a verified source. Never copy a token or point a new login at an occupied directory.

~~~powershell
$env:CLAUDE_CONFIG_DIR = "$HOME\.zeno-profiles\Claude"
New-Item -ItemType Directory -Force $env:CLAUDE_CONFIG_DIR | Out-Null
claude auth login --claudeai
~~~

~~~powershell
$env:CODEX_HOME = "$HOME\.zeno-profiles\Codex"
New-Item -ItemType Directory -Force $env:CODEX_HOME | Out-Null
codex -c cli_auth_credentials_store=file login
~~~

Use the matching directory in Accounts. For other separate profiles, use the actual directory displayed there. The monitor reads supported CLI files only. Keyring-only profiles require a supported separate profile. Retain all OS credential protections. Use the owning official client for renewal. No monitor-initiated refresh, logout or account switching is needed.

## Dashboard

Double-click the taskbar widget. Settings supports monitoring, names, source files, directory selection, ordering within providers, additional accounts, independent polling intervals and Test / refresh. Zero minutes inherits the general interval. The compact view shows the first two enabled rows per provider. Refresh now requests every enabled source. Removing a monitor profile preserves the login. On first installation, legacy general preferences and extra paths are imported with additional sources disabled. Settings and usage cache live under %APPDATA%\CodeZenoFourProfiles.

S and W are session and weekly windows. A dash means not reported. A weekly-only Codex response has no session percentage. Review and model quotas are separate. A tilde marks stale readings. Hover over reset countdowns in Settings for exact local times. Widget markers use 75, 90 and 100 percent consumed. These thresholds follow Settings. Individual alert types can be muted under each account. Account fingerprints are masked local metadata hints. Locking a hint blocks a changed or missing identifier. Duplicate flags compare paths and known identifiers. Metadata can be incomplete. Compare each subscription with its official usage page.

For uninstall, exit the app, remove its two Start menu shortcuts and the CodeZenoFourProfiles folder under LocalAppData\Programs. Authentication is owned by official applications and remains untouched.
