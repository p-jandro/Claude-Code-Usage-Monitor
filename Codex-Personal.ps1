[CmdletBinding()]
param([ValidateSet("Run","Status","Login")][string]$Mode="Run")
$ErrorActionPreference="Stop"
$root=Join-Path $env:USERPROFILE ".zeno-profiles"
$profilePath=Join-Path $root "Codex-Personal"
$previous=$env:CODEX_HOME
try {
    foreach($path in @($root,$profilePath)) {
        if(!(Test-Path -LiteralPath $path)){New-Item -ItemType Directory -Path $path | Out-Null}
        if((Get-Item -Force -LiteralPath $path).Attributes -band [IO.FileAttributes]::ReparsePoint){throw "Profile links are not supported."}
    }
    $auth=Join-Path $profilePath 'auth.json'
    if((Test-Path -LiteralPath $auth) -and ((Get-Item -Force -LiteralPath $auth).Attributes -band [IO.FileAttributes]::ReparsePoint)){throw "Linked credentials are not supported."}
    if($env:OPENAI_API_KEY -or $env:CODEX_API_KEY -or $env:CODEX_ACCESS_TOKEN){throw "Use a clean shell without credential overrides."}
    $env:CODEX_HOME=$profilePath
    $cli=(Get-Command codex.cmd -CommandType Application -ErrorAction Stop).Source
    $argsForCli=@('-c','cli_auth_credentials_store=file')
    switch($Mode) {
        "Status" { & $cli @argsForCli login status }
        "Login" {
            if(Test-Path -LiteralPath $auth){throw "Existing personal credentials found. Refusing to replace them."}
            & $cli @argsForCli login
        }
        "Run" {
            if(!(Test-Path -LiteralPath $auth)){throw "Personal profile is empty. Run Codex-Personal.ps1 -Mode Login first."}
            & $cli @argsForCli
        }
    }
} finally { $env:CODEX_HOME=$previous }
