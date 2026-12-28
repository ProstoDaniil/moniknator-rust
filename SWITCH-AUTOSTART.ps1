param([switch]$ConfirmSwitch)
$ErrorActionPreference='Stop'
if(!$ConfirmSwitch){throw 'Explicit user approval required: use -ConfirmSwitch'}
$identity=[Security.Principal.WindowsIdentity]::GetCurrent()
if(!([Security.Principal.WindowsPrincipal]::new($identity).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator))){throw 'Open elevated PowerShell first'}
$root=$PSScriptRoot;$exe=Join-Path $root 'MoniknatorRust.exe';if(!(Test-Path -LiteralPath $exe)){throw 'Missing EXE'}
if(Get-Process -Name moniknator -ErrorAction SilentlyContinue){throw 'Close the old application first'}
$old=Get-ScheduledTask -TaskPath '\' -TaskName Moniknator -ErrorAction SilentlyContinue
if($old -and $old.Settings.Enabled){throw 'Disable the old Moniknator startup yourself first to avoid simultaneous USB writers'}
$reg='HKCU:\Software\Microsoft\Windows\CurrentVersion\Run';$prop=(Get-ItemProperty -LiteralPath $reg).PSObject.Properties['MoniknatorRust']
if($prop -and $prop.Value -ne ('"'+$exe+'" --minimized')){throw 'Another Moniknator Rust Run entry exists; inspect and remove it first'}
$existing=Get-ScheduledTask -TaskPath '\' -TaskName MoniknatorRust -ErrorAction SilentlyContinue
if($existing){if($existing.Actions.Count -ne 1 -or $existing.Actions[0].Execute -ne $exe -or $existing.Actions[0].Arguments -ne '--minimized'){throw 'A different MoniknatorRust task already exists; inspect first'};Enable-ScheduledTask -TaskPath '\' -TaskName MoniknatorRust|Out-Null}else{
 $action=New-ScheduledTaskAction -Execute $exe -Argument '--minimized' -WorkingDirectory $root
 $trigger=New-ScheduledTaskTrigger -AtLogOn -User $identity.Name
 $principal=New-ScheduledTaskPrincipal -UserId $identity.Name -LogonType Interactive -RunLevel Highest
 $settings=New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -MultipleInstances IgnoreNew -ExecutionTimeLimit ([TimeSpan]::Zero)
 Register-ScheduledTask -TaskPath '\' -TaskName MoniknatorRust -Action $action -Trigger $trigger -Principal $principal -Settings $settings|Out-Null
}
if($prop){Remove-ItemProperty -LiteralPath $reg -Name MoniknatorRust}
Get-ScheduledTask -TaskPath '\' -TaskName MoniknatorRust|Select TaskName,State