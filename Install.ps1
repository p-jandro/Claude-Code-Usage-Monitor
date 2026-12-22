[CmdletBinding()]
param([switch]$VerifyOnly)
$ErrorActionPreference="Stop"
$destination=Join-Path $env:LOCALAPPDATA 'Programs\CodeZenoFourProfiles'
$files=@('claude-code-usage-monitor.exe','LICENSE','WINDOWS-PROFILES.md','Codex-Personal.ps1')
foreach($file in $files){
    if(!(Test-Path -LiteralPath (Join-Path $PSScriptRoot $file) -PathType Leaf)){throw "Missing package file $file"}
}
if($VerifyOnly){return}
New-Item -ItemType Directory -Force -Path $destination | Out-Null
if((Get-Item -LiteralPath $destination).Attributes -band [IO.FileAttributes]::ReparsePoint){throw "Linked install directory is not supported."}
foreach($file in $files){
    $target=Join-Path $destination $file
    if((Test-Path -LiteralPath $target) -and ((Get-Item -Force -LiteralPath $target).Attributes -band [IO.FileAttributes]::ReparsePoint)){throw "Linked destination found."}
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot $file) -Destination $target -Force
}
$programs=[Environment]::GetFolderPath("Programs")
$shell=New-Object -ComObject WScript.Shell
$shortcut=$shell.CreateShortcut((Join-Path $programs 'CodeZeno Four Profiles.lnk'))
$shortcut.TargetPath=Join-Path $destination $files[0]
$shortcut.WorkingDirectory=$destination
$shortcut.Save()
$personal=$shell.CreateShortcut((Join-Path $programs 'Codex Personal.lnk'))
$personal.TargetPath=Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
$personal.Arguments='-NoProfile -File "'+(Join-Path $destination 'Codex-Personal.ps1')+'"'
$personal.WorkingDirectory=$env:USERPROFILE
$personal.Save()
