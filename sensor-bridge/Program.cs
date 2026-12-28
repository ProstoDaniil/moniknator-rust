using LibreHardwareMonitor.Hardware;
using System.Security.Principal;
using System.Text.Json;
using System.Runtime.Versioning;
[assembly:SupportedOSPlatform("windows")]
var admin = new WindowsPrincipal(WindowsIdentity.GetCurrent()).IsInRole(WindowsBuiltInRole.Administrator);
var stream = args.Contains("--stream");
Dictionary<string,object?> Result(string status)=>new(){["cpu_temp"]=null,["cpu_mhz"]=null,["cpu_power"]=null,["cpu_fan"]=null,["board_temp"]=null,["storage_temp"]=null,["status"]=status};
bool HasDependencies(params string[] files){try{if(!files.All(f=>File.Exists(Path.Combine(AppContext.BaseDirectory,f))))return false;foreach(var f in files){var p=Path.Combine(AppContext.BaseDirectory,f);var name=System.Reflection.AssemblyName.GetAssemblyName(p);if(!AppDomain.CurrentDomain.GetAssemblies().Any(a=>a.GetName().Name==name.Name))System.Runtime.Loader.AssemblyLoadContext.Default.LoadFromAssemblyPath(p);}return true;}catch{return false;}}
void Output(Dictionary<string,object?> result){Console.WriteLine(JsonSerializer.Serialize(result));Console.Out.Flush();}
if(!admin){Output(Result("LHM CPU needs administrator"));return;}
try {
 var c = new Computer { IsCpuEnabled=true,IsGpuEnabled=false };
 c.Open();
 // Optional groups cannot break CPU measurements if their upstream dependencies are unavailable.
 if(HasDependencies("System.Management.dll","System.IO.Ports.dll","BlackSharp.Core.dll","HidSharp.dll","RAMSPDToolkit-NDD.dll"))try{c.IsMotherboardEnabled=true;}catch{}
 if(HasDependencies("System.Management.dll","BlackSharp.Core.dll","DiskInfoToolkit.dll"))try{c.IsStorageEnabled=true;}catch{}
 try {
  int tick=0;float? savedDiskTemp=null;float? savedFan=null;float? savedBoard=null;
  do {
    var result=Result("LHM sensor unavailable");
    foreach(var hw in c.Hardware.Where(h=>h.HardwareType==HardwareType.Cpu)) {
      hw.Update();foreach(var sub in hw.SubHardware)sub.Update();
      var sensors=hw.Sensors.Concat(hw.SubHardware.SelectMany(s=>s.Sensors)).ToArray();
      float? Read(SensorType type,Func<string,bool> match) => sensors.Where(s=>s.SensorType==type&&match(s.Name)&&s.Value.HasValue&&float.IsFinite(s.Value.Value)&&s.Value.Value>0).Select(s=>(float?)s.Value!.Value).FirstOrDefault();
      string Lower(string s)=>s.ToLowerInvariant();
      var temp=Read(SensorType.Temperature,s=>Lower(s).Contains("tctl")||Lower(s).Contains("tdie"))
        ?? Read(SensorType.Temperature,s=>Lower(s).Contains("package")||Lower(s).Contains("core average"))
        ?? Read(SensorType.Temperature,s=>true);
      var clock=sensors.Where(s=>s.SensorType==SensorType.Clock&&Lower(s.Name).Contains("core")&&s.Value is >0).Select(s=>s.Value!.Value).ToArray();
      var power=Read(SensorType.Power,s=>Lower(s).Contains("package")||Lower(s).Contains("ppt"));
      result["cpu_temp"]=temp is >0 and <150?temp:null;
      result["cpu_mhz"]=clock.Length>0?clock.Average():null;
      result["cpu_power"]=power is >0 and <500?power:null;
    }
    try{if(tick%3==0)foreach(var board in c.Hardware.Where(h=>h.HardwareType==HardwareType.Motherboard)){
      board.Update();foreach(var sub in board.SubHardware)sub.Update();
      var all=board.Sensors.Concat(board.SubHardware.SelectMany(s=>s.Sensors)).ToArray();
      var fan=all.FirstOrDefault(x=>x.SensorType==SensorType.Fan&&x.Name.Contains("CPU",StringComparison.OrdinalIgnoreCase)&&x.Value is >0);
      var temp=all.FirstOrDefault(x=>x.SensorType==SensorType.Temperature&&(x.Name.Contains("System",StringComparison.OrdinalIgnoreCase)||x.Name.Contains("Motherboard",StringComparison.OrdinalIgnoreCase))&&x.Value is >0 and <150);
      savedFan=fan?.Value;savedBoard=temp?.Value;
    }}catch{}
    try{if(tick++%12==0){var temps=new List<float>();foreach(var disk in c.Hardware.Where(h=>h.HardwareType==HardwareType.Storage)){disk.Update();foreach(var sensor in disk.Sensors){if(sensor.SensorType==SensorType.Temperature&&sensor.Value is >0 and <150){temps.Add(sensor.Value.Value);}}}savedDiskTemp=temps.Count>0?temps.Max():null;}}catch{savedDiskTemp=null;}
    result["storage_temp"]=savedDiskTemp;result["cpu_fan"]=savedFan;result["board_temp"]=savedBoard;
    result["status"]=result["cpu_temp"]!=null?"LibreHardwareMonitor .NET 10":"LHM sensor unavailable";
    Output(result);
    if(stream)Thread.Sleep(800);
  }while(stream);
 }finally{c.Close();}
}catch(Exception e){Output(Result("LHM "+e.GetType().Name));}
