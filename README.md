# Nobody Mod Manager

A standalone Windows launcher and in-game Mods menu for *Nobody – The Turnaround*. Import, enable, update, and remove managed mods. Check compatibility before playing and see which plugins BepInEx loaded from the game's title screen.

## Requirements

- A working Windows x64 copy of *Nobody – The Turnaround*. Game build **10051** was used for verification.
- [BepInEx 6 IL2CPP for Windows x64](https://docs.bepinex.dev/master/articles/user_guide/installation/unity_il2cpp.html). The tested BepInEx build is **6.0.0-be.791**. Run the game once with BepInEx to initialize it, then close it.
- Microsoft Edge WebView2 Runtime for the Tauri launcher.

## Run

1. Close the game and back up your saves. Extract the launcher into its own writable folder. Keep `NobodyModManager.exe` and `NobodyModManager.dll` together.
2. Open the launcher and browse to `Nobody.exe` in your game folder. If the launcher flags a missing game or loader file, fix the installation and select the executable again.
3. Select **Add Mod** and choose a plugin DLL or a ZIP containing one plugin DLL. Select the mods you want, resolve any compatibility issues shown in the launcher, then select **Play**.
4. Open **Mods** from the game's title screen to see what loaded. The Mobile eShop preview exposes **Show phone eShop icon**. Restart the game after changing that option.

[Ship All](https://www.nexusmods.com/nobodytheturnaround/mods/2) and [Mobile eShop](https://www.nexusmods.com/nobodytheturnaround/mods/3) are optional mods distributed separately.

The launcher saves your game path and mod selection in `settings.toml` next to the executable. It uses a private root at `Nobody Mod Manager\BepInEx` under the selected game folder. The private config persists when you disable and re-enable a mod. The plugins in your ordinary `BepInEx\plugins` folder are used when you open the game via your usual route. Close the game before launching another session.

When upgrading the launcher, keep `settings.toml`, `mods`, and `catalog` beside the executable. The launcher recognizes existing Ship All and Mobile eShop packages by their original GUIDs. Imported mods start disabled.

Select an installed mod and choose **Update…** to preview a newer DLL or ZIP with the same plugin GUID. Updating preserves your selection and mod configuration. **Remove…** removes the Manager's package and clears its selection. If an enabled mod requires the package, disable that mod before removing the package. The game's saves, its ordinary BepInEx plugins, and the Manager's private configuration stay on disk.

The compatibility panel checks the selected mod set for declared incompatibilities, missing or disabled required dependencies, version mismatches, and dependency cycles. **Load order** shows the relative order implied by valid dependency declarations. BepInEx applies that order at startup. Runtime or gameplay compatibility depends on testing the relevant mod versions together.

This preview accepts standalone BepInEx 6 IL2CPP plugin DLLs. A supported ZIP can contain a single DLL and plain-text documentation. Archives that need extra DLLs or runtime assets are outside this preview's import format. Play checks exact version requirements (such as `1.2.3`) and minimum requirements (such as `>=1.2.3`), and reports unsupported range syntax.

This build targets direct startup on Windows x64. Steam restart and argument forwarding are unverified. The in-game menu can edit boolean options that a mod exposes for editing.

## Support

Include the Manager version, game build, BepInEx build, selected mods and their versions, and the shortest steps to reproduce. **Open log** opens the Manager-run BepInEx log. Share the relevant lines with personal details and save data omitted.

## Remove the manager

Close the game and launcher, then remove the extracted launcher folder. You can also move the game's private `Nobody Mod Manager` folder out of the game directory; it contains the manager's config and logs. Keep that folder if you want your managed mod settings back later.

## Build

Use the Rust Windows MSVC toolchain, Visual Studio C++ Build Tools, and a .NET SDK with the .NET 6 targeting pack.

```powershell
cargo test --locked
cargo build --locked --release --manifest-path tauri-launcher/Cargo.toml
dotnet build .\in-game -c Release "-p:GameDir=C:\Path to your game"
```

The game directory supplied at build time must have generated BepInEx IL2CPP interop assemblies. The Tauri launcher executable is in `tauri-launcher\target\release` by default and uses Windows' Microsoft Edge WebView2 Runtime.

## Test fixtures

Build `tests\fixture-mod\FixtureMod.csproj` with the same `GameDir`. Use the defaults for 1.0.0, `-p:FixtureVersion=1.1.0` for the update, and `-p:Dependent=true` for the original dependency fixture. Build again with each of `-p:Variant=minimum`, `-p:Variant=conflict`, and `-p:Variant=invalid`. Copy the DLL from each build into one scratch directory. Zip the 1.0.0 DLL into `Manager-Test-Mod.zip` in that directory.

Set `NMM_FIXTURE_DIR` to that directory and run `cargo test --locked -- --include-ignored` to include the real DLL and ZIP import tests. The fixture plugins only write a message to the BepInEx log when loaded.

## License and third-party notices

The [project terms](LICENSE) cover personal use, source inspection, and private local modifications. Redistribution, public release of modified versions, and commercial use require prior written permission. See the [third-party notices](THIRD_PARTY_NOTICES.md) for separately licensed material.

The release includes the desktop launcher, in-game plugin, and documentation. Obtain the game, BepInEx, and individual mods separately.

## Development and credits

The Manager is an independent community tool. The maintainer specified the features and visual direction and tested the launcher builds. OpenAI Codex produced substantial portions of the implementation, tests, and documentation. Game assets and third-party software retain their respective ownership and terms.
