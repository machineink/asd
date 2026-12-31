# asd (.NET tool)

[asd](https://github.com/machineink/asd) is a command-line tool for coding agents to plan, claim, verify and close work, and for people to see whether it is on track.

This package installs the native `asd` program as a .NET tool. It does not run on the .NET runtime.

```bash
dotnet tool install --global MachineInk.Asd     # needs the .NET 10 SDK or later
asd init
asd plan new plan.toml
```

It supports `linux-x64`, `linux-arm64`, `osx-x64` and `osx-arm64`. The Linux builds are statically linked and run on any distribution. There is no Windows build: use WSL.

.NET 9 and older SDKs cannot install this kind of tool. Use Homebrew or a [release archive](https://github.com/machineink/asd/releases) there.

To launch `asd` from a .NET application, use [`MachineInk.Asd.Native`](https://www.nuget.org/packages/MachineInk.Asd.Native).

Apache-2.0
