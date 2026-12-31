# MachineInk.Asd.Native

Native [asd](https://github.com/machineink/asd) executables for .NET applications that launch them, for `linux-x64`, `linux-arm64`, `osx-x64` and `osx-arm64`. There is no Windows build.

```bash
dotnet add package MachineInk.Asd.Native
```

NuGet copies the file into your build output. With a `RuntimeIdentifier` it is next to your application. Without one, each platform's file is under `runtimes/<rid>/native/`.

```csharp
using System.Diagnostics;
using System.Runtime.InteropServices;

static string AsdPath()
{
    var local = Path.Combine(AppContext.BaseDirectory, "asd");
    if (File.Exists(local)) return local;
    var os = OperatingSystem.IsMacOS() ? "osx" : "linux";
    var arch = RuntimeInformation.OSArchitecture == Architecture.Arm64 ? "arm64" : "x64";
    return Path.Combine(AppContext.BaseDirectory, "runtimes", $"{os}-{arch}", "native", "asd");
}

var asd = AsdPath();
// NuGet does not record the executable bit.
File.SetUnixFileMode(asd, File.GetUnixFileMode(asd) | UnixFileMode.UserExecute);
var start = new ProcessStartInfo(asd, ["ready"]) { RedirectStandardOutput = true };
start.Environment["ASD_ACTOR"] = "agent:my-app";
using var p = Process.Start(start)!;
Console.WriteLine(p.StandardOutput.ReadToEnd()); // JSON
p.WaitForExit();
```

For the `asd` command on your PATH, install the tool instead: `dotnet tool install -g MachineInk.Asd`.

Apache-2.0
