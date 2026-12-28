$ErrorActionPreference='Stop'
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
$ans=[ordered]@{cpu_temp=$null;cpu_mhz=$null;cpu_power=$null;gpu_temp=$null;gpu_mhz=$null;gpu_power=$null;gpu_fan=$null;gpu=$null;gpu_name=$null;vram_used=$null;vram_total=$null;status='LHM unavailable'}
$comp=$null
function Sample($hw){
 $hw.Update()
 $arr=@($hw.Sensors)
 foreach($sub in $hw.SubHardware){$sub.Update();$arr+=@($sub.Sensors)}
 return $arr
}
function FindValue($s,$type,$pattern){$a=@($s|Where-Object {$_.SensorType.ToString() -eq $type -and $null -ne $_.Value -and $_.Name -match $pattern}|ForEach-Object {[double]$_.Value});if($a.Count){return ($a|Measure-Object -Average).Average};return $null}
try{
 # Existing unmodified LibreHardwareMonitor DLL, optional and read-only.
 $dll=Join-Path $PSScriptRoot 'LibreHardwareMonitorLib.dll'
 if(!(Test-Path -LiteralPath $dll)){throw 'Missing LHM DLL'}
 Add-Type -LiteralPath $dll
 $comp=New-Object LibreHardwareMonitor.Hardware.Computer
 $comp.IsCpuEnabled=$true
 $comp.IsGpuEnabled=$true
 $comp.Open()
 foreach($hw in $comp.Hardware){
   $s=Sample $hw
   if($hw.HardwareType.ToString() -eq 'Cpu'){
      $ans.cpu_temp=FindValue $s 'Temperature' 'tctl|tdie|package|core average|core max|ccd'
      if($null -eq $ans.cpu_temp){$ans.cpu_temp=FindValue $s 'Temperature' '.'}
      $ans.cpu_mhz=FindValue $s 'Clock' 'core #[0-9]|cpu core'
      $ans.cpu_power=FindValue $s 'Power' 'package|ppt'
   } elseif($hw.HardwareType.ToString() -match '^Gpu'){
      if(!$ans.gpu_name){$ans.gpu_name=$hw.Name;$ans.gpu_temp=FindValue $s 'Temperature' 'core|gpu';$ans.gpu_mhz=FindValue $s 'Clock' 'core|gpu';$ans.gpu_power=FindValue $s 'Power' 'total|package|board';$ans.gpu=FindValue $s 'Load' 'gpu core';$ans.gpu_fan=FindValue $s 'Control' 'fan';$a=FindValue $s 'SmallData' 'memory used';$b=FindValue $s 'SmallData' 'memory total';if($null -ne $a -and $null -ne $b){$ans.vram_used=$a/1024;$ans.vram_total=$b/1024}}
   }
 }
 $ans.status='LibreHardwareMonitor'
}catch{
 $ans.status='LHM unavailable (permission/runtime)'
 foreach($ns in 'root/LibreHardwareMonitor','root/OpenHardwareMonitor'){
  try{
    $items=Get-CimInstance -Namespace $ns -ClassName Sensor -ErrorAction Stop
    $cpu=$items|Where-Object {$_.SensorType -eq 'Temperature' -and $_.Name -match 'tctl|tdie|package|core average|cpu'} |Select-Object -First 1
    if($cpu){$ans.cpu_temp=[double]$cpu.Value;$ans.status='Existing WMI sensor';break}
  }catch{}
 }
}finally{if($comp){try{$comp.Close()}catch{}}}
$ans|ConvertTo-Json -Compress
