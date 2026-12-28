param([switch]$ConfirmRollback)
$ErrorActionPreference='Stop'
if(!$ConfirmRollback){throw 'Explicit user approval required: use -ConfirmRollback'}
$t=Get-ScheduledTask -TaskPath '\' -TaskName MoniknatorRust -ErrorAction SilentlyContinue
if($t){$exe=Join-Path $PSScriptRoot 'MoniknatorRust.exe';if($t.Actions[0].Execute -ne $exe){throw 'Different installation; no changes made'};Disable-ScheduledTask -TaskPath '\' -TaskName MoniknatorRust|Out-Null}
Write-Output 'Rust startup disabled; other tasks and user configuration unchanged'