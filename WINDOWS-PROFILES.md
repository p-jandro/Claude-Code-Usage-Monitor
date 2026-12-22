# Four profiles for Windows

This independent MIT fork of CodeZeno v2.27.1 uses the existing Windows tray, editor and account workers. Extract the entire zip and run claude-code-usage-monitor.exe. This is an unsigned preview. Double-click the widget to open the dashboard. In Settings enable Claude and Codex and expand their accounts for the complete list. Refresh now polls all enabled accounts. Existing upstream settings stay separate in %APPDATA%\ClaudeCodeUsageMonitor. This edition uses %APPDATA%\CodeZenoFourProfiles. Exit any other CodeZeno instance before starting.

## Connect the desktop subscriptions later

The CLI rows pin the current file paths at first launch. The Desktop rows are independent official CLI profiles. They do not read app cookies or follow changes in Desktop. Run each block in a fresh PowerShell window and close that window after login. Select the corresponding Desktop subscription in the browser. Do not copy tokens. Never point either block at an existing CLI home.

~~~powershell
$env:CLAUDE_CONFIG_DIR = "$HOME\.zeno-profiles\Claude"
New-Item -ItemType Directory -Force $env:CLAUDE_CONFIG_DIR | Out-Null
claude auth login --claudeai
~~~

~~~powershell
$env:CODEX_HOME = "$HOME\.zeno-profiles\Codex"
New-Item -ItemType Directory -Force $env:CODEX_HOME | Out-Null
codex login
~~~

Return to Settings and refresh. Compare each subscription with its official usage page. Matching identifier hints or matching paths flag duplicates. A fingerprint is a masked hint from local metadata, not proof of an authenticated identity. Claude uses oauthAccount.accountUuid in the associated CLI settings and Codex uses tokens.account_id. Metadata can be missing or stale. If a CLI uses keyring-only storage the monitor cannot read it. Leave credential protection enabled. The monitor never renews these profile tokens. Use the owning CLI in the corresponding environment to renew expired sessions.

## Reading the widget

S and W are the upstream session and weekly slots. A dash means missing data. Times are rounded down. A tilde marks stale data. Exclamation marks flag 75 and 90 percent consumption and × marks exhaustion. The notification sliders affect alerts. Used or remaining follows the dashboard preference. The initial four theme bindings use default and account_1 for each provider. Adding accounts or retiring IDs requires editing the compact theme in Studio to change these bindings. Removing a monitor profile leaves the login intact.

The provider endpoints are existing upstream integrations and can change. No new dependencies, server or local API. Settings, cached quota data and alert state are local files. Keep them private. Provider-specific details, retry scheduling and additional theme behavior follow upstream. Per-account scheduling, dedicated single-account refresh, automatic settings import, and verification of all Desktop accounts remain open.
