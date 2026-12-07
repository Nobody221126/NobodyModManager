//! Launcher core. No game is started until `launch` is explicitly called.
use serde::{Deserialize, Serialize};
mod catalog;
mod compatibility;
pub use catalog::manage::{apply_update, prepare_update, remove_mod, PreparedUpdate};
pub use compatibility::{compatibility, CompatibilityIssue, CompatibilityReport, LoadRelation};
mod packages;
use std::{
    collections::BTreeSet,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Child, Command},
    sync::atomic::{AtomicU64, Ordering},
};

#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub game_exe: Option<PathBuf>,
    pub enabled: BTreeSet<String>,
}

#[derive(Debug, Clone)]
pub struct ModStatus {
    pub id: String,
    pub name: String,
    pub plugin_name: Option<String>,
    pub version: String,
    pub available: bool,
}

struct Package {
    id: &'static str,
    name: &'static str,
    file: &'static str,
}
const PACKAGES: [Package; 2] = [
    Package {
        id: "com.nobody221126.nobodyorderautomation",
        name: "Ship All",
        file: "NobodyOrderAutomation.dll",
    },
    Package {
        id: "com.nobodymobileeshop.plugin",
        name: "Mobile eShop",
        file: "NobodyMobileEShop.dll",
    },
];
const MARKER: &str = "Nobody Mod Manager private loader v1\n";
static SERIAL: AtomicU64 = AtomicU64::new(0);
fn err(context: &str, e: impl std::fmt::Display) -> String {
    format!("{context}: {e}")
}
fn unique() -> String {
    format!(
        "{}-{}",
        std::process::id(),
        SERIAL.fetch_add(1, Ordering::Relaxed)
    )
}

pub fn load_settings(home: &Path) -> Result<Settings, String> {
    let path = home.join("settings.toml");
    match fs::read_to_string(&path) {
        Ok(s) => {
            let settings: Settings =
                toml::from_str(&s).map_err(|e| err("Invalid settings.toml", e))?;
            validate_settings(&settings)?;
            Ok(settings)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
        Err(e) => Err(err("Cannot read settings.toml", e)),
    }
}
fn validate_settings(s: &Settings) -> Result<(), String> {
    if let Some(p) = &s.game_exe {
        if !p.is_absolute() {
            return Err("Game executable path must be absolute".into());
        }
    }
    if s.enabled
        .iter()
        .any(|id| id.is_empty() || id.chars().any(char::is_control))
    {
        return Err("Invalid mod ID".into());
    }
    Ok(())
}
pub fn save_settings(home: &Path, settings: &Settings) -> Result<(), String> {
    validate_settings(settings)?;
    let data = toml::to_string_pretty(settings).map_err(|e| err("Cannot serialize settings", e))?;
    fs::create_dir_all(home).map_err(|e| err("Cannot create launcher directory", e))?;
    let tmp = home.join(format!(".settings-{}.tmp", unique()));
    let result = (|| {
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(|e| err("Cannot create temporary settings", e))?;
        f.write_all(data.as_bytes())
            .and_then(|_| f.sync_all())
            .map_err(|e| err("Cannot write settings", e))?;
        drop(f);
        replace_file(&tmp, &home.join("settings.toml"))
            .map_err(|e| err("Cannot replace settings", e))
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}
#[cfg(windows)]
fn replace_file(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
    };
    let a: Vec<u16> = from.as_os_str().encode_wide().chain(Some(0)).collect();
    let b: Vec<u16> = to.as_os_str().encode_wide().chain(Some(0)).collect();
    if unsafe {
        MoveFileExW(
            a.as_ptr(),
            b.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    } == 0
    {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}
#[cfg(not(windows))]
fn replace_file(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::rename(from, to)
}

fn display_name(id: &str, fallback: &str) -> String {
    PACKAGES
        .iter()
        .find(|p| p.id.eq_ignore_ascii_case(id))
        .map_or_else(|| fallback.to_owned(), |p| p.name.to_owned())
}
pub fn list_mods(home: &Path) -> Result<Vec<ModStatus>, String> {
    Ok(catalog::statuses(home, &catalog::inventory(home)?))
}
pub fn inspect_mods(
    home: &Path,
    settings: &Settings,
) -> Result<(Vec<ModStatus>, CompatibilityReport), String> {
    validate_settings(settings)?;
    let all = catalog::inventory(home)?;
    let mut mods = catalog::statuses(home, &all);
    let unknown: Vec<_> = settings
        .enabled
        .iter()
        .filter(|id| !mods.iter().any(|entry| &entry.id == *id))
        .map(|id| ModStatus {
            id: id.clone(),
            name: display_name(id, id),
            plugin_name: None,
            version: "Unknown".into(),
            available: false,
        })
        .collect();
    mods.extend(unknown);
    Ok((mods, compatibility::evaluate(&all, &settings.enabled)))
}

pub fn set_mod_enabled(home: &Path, id: String, enabled: bool) -> Result<Settings, String> {
    let _lock = platform::lock_home(home)?;
    let mut settings = load_settings(home)?;
    if enabled {
        if !catalog::inventory(home)?.contains_key(&id) {
            return Err("Package is missing or unsupported. Install a supported package before enabling this mod".into());
        }
        settings.enabled.insert(id);
    } else {
        settings.enabled.remove(&id);
    }
    save_settings(home, &settings)?;
    Ok(settings)
}
pub fn import_mod(home: &Path, source: &Path) -> Result<ModStatus, String> {
    let _lock = platform::lock_home(home)?;
    catalog::import(home, source)
}
pub fn log_path(game_exe: &Path) -> Option<PathBuf> {
    Some(
        game_exe
            .parent()?
            .join("Nobody Mod Manager")
            .join("BepInEx")
            .join("LogOutput.log"),
    )
}

fn no_link(path: &Path) -> Result<(), String> {
    let m = fs::symlink_metadata(path)
        .map_err(|e| err(&format!("Cannot inspect {}", path.display()), e))?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 {
            return Err(format!("Reparse point is not allowed: {}", path.display()));
        }
    }
    if m.file_type().is_symlink() {
        return Err(format!("Symbolic link is not allowed: {}", path.display()));
    }
    Ok(())
}
fn check_tree(path: &Path) -> Result<(), String> {
    no_link(path)?;
    if path.is_dir() {
        for item in fs::read_dir(path).map_err(|e| err("Cannot inspect directory", e))? {
            check_tree(&item.map_err(|e| err("Cannot inspect entry", e))?.path())?;
        }
    }
    Ok(())
}
fn copy_tree(src: &Path, dst: &Path) -> Result<(), String> {
    no_link(src)?;
    let meta = fs::metadata(src).map_err(|e| err("Cannot inspect source", e))?;
    if meta.is_dir() {
        fs::create_dir_all(dst).map_err(|e| err("Cannot create runtime directory", e))?;
        no_link(dst)?;
        for entry in fs::read_dir(src).map_err(|e| err("Cannot read runtime directory", e))? {
            let entry = entry.map_err(|e| err("Cannot inspect runtime entry", e))?;
            copy_tree(&entry.path(), &dst.join(entry.file_name()))?;
        }
    } else if meta.is_file() {
        if dst.exists() {
            no_link(dst)?;
        }
        fs::copy(src, dst).map_err(|e| err("Cannot copy runtime file", e))?;
    } else {
        return Err(format!("Unsupported runtime entry: {}", src.display()));
    }
    Ok(())
}
fn required_file(p: &Path) -> Result<(), String> {
    no_link(p)?;
    if !p.is_file() {
        return Err(format!("Required file missing: {}", p.display()));
    }
    Ok(())
}
/// Checks the selected executable and its local loader installation without running the game.
pub fn check_game_installation(exe: &Path) -> Result<&Path, String> {
    if !exe.is_absolute()
        || !exe
            .file_name()
            .is_some_and(|name| name.eq_ignore_ascii_case("Nobody.exe"))
    {
        return Err("Select Nobody.exe from the game folder".into());
    }
    required_file(exe).map_err(|error| err("Game executable is unavailable", error))?;
    let game = exe.parent().ok_or("Game directory missing")?;
    if !game.join("Nobody_Data").is_dir() || !game.join("GameAssembly.dll").is_file() {
        return Err(
            "Select Nobody.exe in the folder containing Nobody_Data and GameAssembly.dll".into(),
        );
    }
    for rel in ["winhttp.dll", "doorstop_config.ini"] {
        let file = game.join(rel);
        if !file.is_file() {
            return Err(format!("Doorstop is incomplete (missing {rel}). Extract BepInEx 6 IL2CPP for Windows x64 into the game folder."));
        }
        required_file(&file)?;
    }
    for dir in ["dotnet", "BepInEx", "BepInEx/core"] {
        let path = game.join(dir);
        if !path.is_dir() {
            return Err(format!(
                "BepInEx 6 IL2CPP is incomplete (missing {dir}). Extract it into the game folder."
            ));
        }
        no_link(&path)?;
    }
    for rel in [
        "dotnet/coreclr.dll",
        "BepInEx/core/BepInEx.Unity.IL2CPP.dll",
        "BepInEx/core/BepInEx.Core.dll",
    ] {
        let file = game.join(rel);
        if !file.is_file() {
            return Err(format!(
                "BepInEx 6 IL2CPP is incomplete (missing {rel}). Extract it into the game folder."
            ));
        }
        required_file(&file)?;
    }
    Ok(game)
}
fn preflight<'a>(
    home: &Path,
    s: &'a Settings,
) -> Result<(&'a Path, &'a Path, Vec<PathBuf>), String> {
    validate_settings(s)?;
    let exe = s.game_exe.as_deref().ok_or("Select Nobody.exe first")?;
    let game = check_game_installation(exe)?;
    let selected = catalog::resolve(home, &s.enabled)?;
    let mut selected = selected;
    let manager = home.join("NobodyModManager.dll");
    if manager.exists() {
        required_file(&manager)?;
        selected.push(manager);
    }
    Ok((exe, game, selected))
}
fn private_root(game: &Path) -> Result<PathBuf, String> {
    let parent = game.join("Nobody Mod Manager");
    let marker = parent.join(".nobody-mod-manager-owner");
    if parent.exists() {
        no_link(&parent)?;
        required_file(&marker)?;
        if fs::read_to_string(&marker).map_err(|e| err("Cannot read ownership marker", e))?
            != MARKER
        {
            return Err("Private loader ownership marker does not match".into());
        }
    } else {
        fs::create_dir(&parent).map_err(|e| err("Cannot create private loader directory", e))?;
        fs::write(&marker, MARKER).map_err(|e| err("Cannot write ownership marker", e))?;
    }
    let root = parent.join("BepInEx");
    if root.exists() {
        no_link(&root)?;
    } else {
        fs::create_dir(&root).map_err(|e| err("Cannot create private BepInEx", e))?;
    }
    let source = game.join("BepInEx");
    no_link(&source)?;
    // Copy runtime only on first initialization; preserve the private config thereafter.
    for name in ["core", "interop", "metadata", "unity-libs"] {
        let src = source.join(name);
        let dst = root.join(name);
        if src.exists() && !dst.exists() {
            let temp = root.join(format!(".seed-{name}"));
            if temp.exists() {
                check_tree(&temp)?;
                fs::remove_dir_all(&temp)
                    .map_err(|e| err("Cannot remove incomplete runtime seed", e))?;
            }
            copy_tree(&src, &temp)?;
            fs::rename(&temp, &dst).map_err(|e| err("Cannot complete runtime seed", e))?;
        } else if dst.exists() {
            check_tree(&dst)?;
        }
    }
    let config = root.join("config");
    if !config.exists() {
        fs::create_dir(&config).map_err(|e| err("Cannot create config directory", e))?;
    }
    no_link(&config)?;
    let original_cfg = source.join("config").join("BepInEx.cfg");
    let private_cfg = config.join("BepInEx.cfg");
    if original_cfg.exists() && !private_cfg.exists() {
        no_link(&source.join("config"))?;
        copy_tree(&original_cfg, &private_cfg)?;
    }
    required_file(&root.join("core/BepInEx.Unity.IL2CPP.dll"))?;
    required_file(&root.join("core/BepInEx.Core.dll"))?;
    Ok(root)
}
fn check_managed_plugins(path: &Path, partial: bool) -> Result<(), String> {
    no_link(path)?;
    if !path.is_dir() {
        return Err(format!("Expected directory: {}", path.display()));
    }
    let inventory_path = path.join(".nmm-inventory.toml");
    let inventory: Inventory = if inventory_path.exists() {
        required_file(&inventory_path)?;
        toml::from_str(
            &fs::read_to_string(&inventory_path).map_err(|e| err("Cannot read inventory", e))?,
        )
        .map_err(|e| err("Invalid plugin inventory", e))?
    } else {
        Inventory::default()
    };
    let mut seen = BTreeSet::new();
    for item in fs::read_dir(path).map_err(|e| err("Cannot inspect managed plugins", e))? {
        let item = item.map_err(|e| err("Cannot inspect plugin entry", e))?;
        let name = item.file_name();
        if name == ".nmm-inventory.toml" {
            continue;
        }
        let name_text = name.to_string_lossy();
        if let Some(leaf) = inventory.packages.get(name_text.as_ref()) {
            if name_text.len() != 64
                || !name_text
                    .bytes()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
                || !safe_stage_leaf(leaf)
            {
                return Err("Invalid managed plugin inventory".into());
            }
            no_link(&item.path())?;
            if !item.path().is_dir() {
                return Err("Expected managed plugin directory".into());
            }
            let mut children =
                fs::read_dir(item.path()).map_err(|e| err("Cannot inspect managed package", e))?;
            let Some(child) = children.next() else {
                if partial {
                    seen.insert(name_text.to_string());
                    continue;
                } else {
                    return Err("Missing managed DLL".into());
                }
            };
            let child = child.map_err(|e| err("Cannot inspect managed DLL", e))?;
            if child.file_name() != std::ffi::OsStr::new(leaf) || children.next().is_some() {
                return Err("Unexpected entry in managed package".into());
            }
            required_file(&child.path())?;
            seen.insert(name_text.to_string());
            continue;
        }
        if !PACKAGES.iter().any(|p| name == p.file) && name != "NobodyModManager.dll" {
            return Err(format!(
                "Unexpected file in managed plugins: {}",
                item.path().display()
            ));
        }
        no_link(&item.path())?;
        if !item.path().is_file() {
            return Err(format!("Expected plugin file: {}", item.path().display()));
        }
    }
    if !partial && seen.len() != inventory.packages.len() {
        return Err("Managed plugin inventory is incomplete".into());
    }
    for (key, leaf) in &inventory.packages {
        if key.len() != 64
            || !key
                .bytes()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
            || !safe_stage_leaf(leaf)
        {
            return Err("Invalid managed plugin inventory".into());
        }
    }
    Ok(())
}
#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Inventory {
    packages: std::collections::BTreeMap<String, String>,
}
fn safe_stage_leaf(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains(['/', '\\', ':'])
        && !name.ends_with(['.', ' '])
        && !name.chars().any(char::is_control)
        && name.to_ascii_lowercase().ends_with(".dll")
        && !name.eq_ignore_ascii_case("NobodyModManager.dll")
}
fn stage(root: &Path, selected: &[PathBuf]) -> Result<(), String> {
    let plugins = root.join("plugins");
    let backup = root.join("plugins.nmm-backup");
    let staging = root.join("plugins.nmm-staging");
    for p in [&plugins, &backup, &staging] {
        if p.exists() {
            check_managed_plugins(p, p == &staging)?;
        }
    }
    if backup.exists() {
        if plugins.exists() {
            fs::remove_dir_all(&backup).map_err(|e| err("Cannot remove previous backup", e))?;
        } else {
            fs::rename(&backup, &plugins).map_err(|e| err("Cannot recover previous plugins", e))?;
        }
    }
    if staging.exists() {
        fs::remove_dir_all(&staging).map_err(|e| err("Cannot remove stale staging", e))?;
    }
    let mut inventory = Inventory::default();
    for src in selected {
        required_file(src)?;
        let name = src.file_name().ok_or("Invalid package name")?;
        let parent = src.parent().ok_or("Invalid package path")?;
        let catalog_item = parent
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|x| x == "catalog");
        if catalog_item {
            no_link(parent)?;
            let key = parent
                .file_name()
                .and_then(|x| x.to_str())
                .ok_or("Invalid catalog key")?;
            let leaf = name.to_str().ok_or("Invalid DLL name")?;
            if key.len() != 64
                || !key
                    .bytes()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
                || !safe_stage_leaf(leaf)
                || inventory
                    .packages
                    .insert(key.to_owned(), leaf.to_owned())
                    .is_some()
            {
                return Err("Invalid catalog package path".into());
            }
        } else {
            if !PACKAGES.iter().any(|p| name == p.file) && name != "NobodyModManager.dll" {
                return Err("Unexpected legacy package filename".into());
            }
        }
    }
    fs::create_dir(&staging).map_err(|e| err("Cannot create staging", e))?;
    fs::write(
        staging.join(".nmm-inventory.toml"),
        toml::to_string(&inventory).map_err(|e| err("Cannot serialize inventory", e))?,
    )
    .map_err(|e| err("Cannot write inventory", e))?;
    for src in selected {
        let name = src.file_name().ok_or("Invalid package name")?;
        let parent = src.parent().ok_or("Invalid package path")?;
        let catalog_item = parent
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|x| x == "catalog");
        let dest = if catalog_item {
            let target = staging.join(parent.file_name().ok_or("Invalid catalog key")?);
            fs::create_dir(&target)
                .map_err(|e| err("Cannot create managed package directory", e))?;
            target.join(name)
        } else {
            staging.join(name)
        };
        fs::copy(src, dest).map_err(|e| err("Cannot stage mod", e))?;
    }
    if plugins.exists() {
        fs::rename(&plugins, &backup).map_err(|e| err("Cannot back up managed plugins", e))?;
    }
    if let Err(e) = fs::rename(&staging, &plugins) {
        let restore = if backup.exists() {
            fs::rename(&backup, &plugins).err()
        } else {
            None
        };
        return Err(format!(
            "Cannot activate managed plugins: {e}; restore error: {restore:?}"
        ));
    }
    if backup.exists() {
        fs::remove_dir_all(&backup).map_err(|e| err("Cannot remove managed plugin backup", e))?;
    }
    Ok(())
}
pub fn launch(home: &Path, settings: &Settings) -> Result<Child, String> {
    let _launch_lock = platform::lock_launch()?;
    if platform::game_running()? {
        return Err("Nobody.exe is already running".into());
    }
    let _home_lock = platform::lock_home(home)?;
    let (exe, game, selected) = preflight(home, settings)?;
    let root = private_root(game)?;
    stage(&root, &selected)?;
    Command::new(exe)
        .current_dir(game)
        .arg("--doorstop-target-assembly")
        .arg(root.join("core/BepInEx.Unity.IL2CPP.dll"))
        .spawn()
        .map_err(|e| err("Cannot start Nobody.exe", e))
}

#[cfg(windows)]
mod platform {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::{mem::size_of, ptr::null};
    use windows_sys::Win32::{
        Foundation::{
            CloseHandle, GetLastError, ERROR_NO_MORE_FILES, HANDLE, INVALID_HANDLE_VALUE,
            WAIT_ABANDONED, WAIT_OBJECT_0,
        },
        System::{
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
                TH32CS_SNAPPROCESS,
            },
            Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject},
        },
    };
    type Handle = HANDLE;
    pub struct Lock(Handle);
    impl Drop for Lock {
        fn drop(&mut self) {
            unsafe {
                ReleaseMutex(self.0);
                CloseHandle(self.0);
            }
        }
    }
    pub fn lock_launch() -> Result<Lock, String> {
        lock_named("Local\\NobodyModManager.Launch.v1")
    }
    pub fn lock_home(home: &Path) -> Result<Lock, String> {
        let path = match fs::canonicalize(home) {
            Ok(path) => path,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                std::path::absolute(home).map_err(|e| err("Cannot resolve launcher folder", e))?
            }
            Err(error) => return Err(err("Cannot resolve launcher folder", error)),
        };
        let name = path.to_string_lossy().to_lowercase();
        let hash = Sha256::digest(name.as_bytes());
        lock_named(&format!("Local\\NobodyModManager.Catalog.v1.{hash:x}"))
    }
    fn lock_named(name: &str) -> Result<Lock, String> {
        let name: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        unsafe {
            let h = CreateMutexW(null(), 0, name.as_ptr());
            if h.is_null() {
                return Err(err(
                    "Cannot create launcher mutex",
                    std::io::Error::last_os_error(),
                ));
            }
            let wait = WaitForSingleObject(h, 5_000);
            if wait != WAIT_OBJECT_0 && wait != WAIT_ABANDONED {
                CloseHandle(h);
                return Err("Another launcher is busy. Try again.".into());
            }
            Ok(Lock(h))
        }
    }
    pub fn game_running() -> Result<bool, String> {
        unsafe {
            let h = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if h == INVALID_HANDLE_VALUE {
                return Err(err(
                    "Cannot enumerate processes",
                    std::io::Error::last_os_error(),
                ));
            }
            let mut e = PROCESSENTRY32W {
                dwSize: size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            let mut ok = Process32FirstW(h, &mut e);
            if ok == 0 {
                let error = GetLastError();
                CloseHandle(h);
                return if error == ERROR_NO_MORE_FILES {
                    Ok(false)
                } else {
                    Err(format!("Cannot enumerate processes: Windows error {error}"))
                };
            }
            while ok != 0 {
                let end = e
                    .szExeFile
                    .iter()
                    .position(|&x| x == 0)
                    .unwrap_or(e.szExeFile.len());
                if String::from_utf16_lossy(&e.szExeFile[..end]).eq_ignore_ascii_case("Nobody.exe")
                {
                    CloseHandle(h);
                    return Ok(true);
                }
                ok = Process32NextW(h, &mut e);
            }
            let error = GetLastError();
            CloseHandle(h);
            if error != ERROR_NO_MORE_FILES {
                return Err(format!("Cannot enumerate processes: Windows error {error}"));
            }
            Ok(false)
        }
    }
}
#[cfg(not(windows))]
mod platform {
    use std::path::Path;
    pub struct Lock;
    pub fn lock_launch() -> Result<Lock, String> {
        Err("Launching is only supported on Windows".into())
    }
    pub fn lock_home(_home: &Path) -> Result<Lock, String> {
        Ok(Lock)
    }
    pub fn game_running() -> Result<bool, String> {
        Err("Launching is only supported on Windows".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(windows)]
    #[test]
    fn catalogs_in_separate_launcher_folders_do_not_share_a_lock() {
        let first = tempfile::tempdir().unwrap();
        let second = tempfile::tempdir().unwrap();
        let _first_lock = platform::lock_home(first.path()).unwrap();
        assert!(
            std::thread::spawn(move || platform::lock_home(second.path()).is_ok())
                .join()
                .unwrap()
        );
    }
    #[test]
    fn settings_roundtrip_and_corruption() {
        let t = tempfile::tempdir().unwrap();
        let s = Settings {
            game_exe: Some(t.path().join("Nobody.exe")),
            enabled: [PACKAGES[0].id.to_string()].into_iter().collect(),
        };
        save_settings(t.path(), &s).unwrap();
        assert_eq!(load_settings(t.path()).unwrap(), s);
        fs::write(t.path().join("settings.toml"), "invalid = [").unwrap();
        assert!(load_settings(t.path()).is_err());
    }
    #[test]
    fn selected_packages_and_manager_are_staged_and_removed() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path().join("root");
        fs::create_dir(&root).unwrap();
        let a = t.path().join("NobodyOrderAutomation.dll");
        let b = t.path().join("NobodyModManager.dll");
        fs::write(&a, b"a").unwrap();
        fs::write(&b, b"b").unwrap();
        stage(&root, &[a.clone(), b.clone()]).unwrap();
        stage(&root, &[b]).unwrap();
        assert!(!root.join("plugins/NobodyOrderAutomation.dll").exists());
        assert!(root.join("plugins/NobodyModManager.dll").exists());
    }
    #[test]
    fn interrupted_swap_recovers_old_plugins() {
        let t = tempfile::tempdir().unwrap();
        let backup = t.path().join("plugins.nmm-backup");
        fs::create_dir(&backup).unwrap();
        fs::write(backup.join("NobodyOrderAutomation.dll"), b"old").unwrap();
        let missing = t.path().join("missing.dll");
        assert!(stage(t.path(), &[missing]).is_err());
        assert!(t.path().join("plugins/NobodyOrderAutomation.dll").exists());
    }
    #[test]
    fn preflight_reports_incomplete_game_and_loader_before_staging() {
        let t = tempfile::tempdir().unwrap();
        let exe = t.path().join("Nobody.exe");
        fs::write(&exe, b"").unwrap();
        let s = Settings {
            game_exe: Some(exe),
            ..Default::default()
        };
        assert!(preflight(t.path(), &s).unwrap_err().contains("Nobody_Data"));
        fs::create_dir(t.path().join("Nobody_Data")).unwrap();
        fs::write(t.path().join("GameAssembly.dll"), b"").unwrap();
        assert!(preflight(t.path(), &s).unwrap_err().contains("Doorstop"));
        fs::write(t.path().join("winhttp.dll"), b"").unwrap();
        fs::write(t.path().join("doorstop_config.ini"), b"").unwrap();
        assert!(preflight(t.path(), &s).unwrap_err().contains("BepInEx"));
        assert!(!t.path().join("Nobody Mod Manager").exists());
    }
    #[test]
    fn preflight_preserves_caller_executable_path() {
        let t = tempfile::tempdir().unwrap();
        let game = t.path().join("Game with spaces");
        fs::create_dir_all(game.join("dotnet")).unwrap();
        fs::create_dir_all(game.join("BepInEx/core")).unwrap();
        fs::create_dir(game.join("Nobody_Data")).unwrap();
        for rel in [
            "nObOdY.ExE",
            "GameAssembly.dll",
            "winhttp.dll",
            "doorstop_config.ini",
            "dotnet/coreclr.dll",
            "BepInEx/core/BepInEx.Unity.IL2CPP.dll",
            "BepInEx/core/BepInEx.Core.dll",
        ] {
            fs::write(game.join(rel), b"").unwrap();
        }
        let exe = game.join("nObOdY.ExE");
        let s = Settings {
            game_exe: Some(exe.clone()),
            ..Default::default()
        };
        let (actual_exe, actual_game, selected) = preflight(t.path(), &s).unwrap();
        assert_eq!(actual_exe.as_os_str(), exe.as_os_str());
        assert_eq!(actual_game, game);
        assert!(selected.is_empty());
    }
    #[test]
    fn unknown_versions_not_guessed() {
        let t = tempfile::tempdir().unwrap();
        fs::create_dir(t.path().join("mods")).unwrap();
        fs::write(t.path().join("mods/NobodyMobileEShop.dll"), b"fixture").unwrap();
        let m = list_mods(t.path()).unwrap();
        assert!(m[1].available);
        assert_eq!(m[1].version, "Unknown");
    }
    #[test]
    fn unknown_plugins_are_preserved_and_block_swap() {
        let t = tempfile::tempdir().unwrap();
        let plugins = t.path().join("plugins");
        fs::create_dir(&plugins).unwrap();
        fs::write(plugins.join("manual.dll"), b"keep").unwrap();
        assert!(stage(t.path(), &[]).is_err());
        assert_eq!(fs::read(plugins.join("manual.dll")).unwrap(), b"keep");
    }
    #[test]
    fn upgrade_flat_stage_and_recover_partial_catalog_staging() {
        let t = tempfile::tempdir().unwrap();
        let old = t.path().join("plugins");
        fs::create_dir(&old).unwrap();
        fs::write(old.join("NobodyOrderAutomation.dll"), b"old").unwrap();
        let staging = t.path().join("plugins.nmm-staging");
        fs::create_dir(&staging).unwrap();
        let key = "a".repeat(64);
        let inventory = Inventory {
            packages: [(key.clone(), "plugin.dll".into())].into_iter().collect(),
        };
        fs::write(
            staging.join(".nmm-inventory.toml"),
            toml::to_string(&inventory).unwrap(),
        )
        .unwrap();
        fs::create_dir(staging.join(&key)).unwrap();
        stage(t.path(), &[]).unwrap();
        assert!(!old.join("NobodyOrderAutomation.dll").exists());
        assert!(!staging.exists());
        assert!(old.join(".nmm-inventory.toml").exists());
    }
    #[test]
    fn unexpected_file_in_partial_stage_is_preserved() {
        let t = tempfile::tempdir().unwrap();
        let staging = t.path().join("plugins.nmm-staging");
        fs::create_dir(&staging).unwrap();
        fs::write(staging.join("manual.dll"), b"keep").unwrap();
        assert!(stage(t.path(), &[]).is_err());
        assert_eq!(fs::read(staging.join("manual.dll")).unwrap(), b"keep");
    }
    #[test]
    fn incomplete_seed_retries_and_preserves_private_config() {
        let t = tempfile::tempdir().unwrap();
        let core = t.path().join("BepInEx/core");
        fs::create_dir_all(&core).unwrap();
        fs::write(core.join("BepInEx.Core.dll"), b"core").unwrap();
        fs::write(core.join("BepInEx.Unity.IL2CPP.dll"), b"il2cpp").unwrap();
        let root = private_root(t.path()).unwrap();
        fs::write(root.join("config/BepInEx.cfg"), b"private").unwrap();
        fs::rename(root.join("core"), root.join(".seed-core")).unwrap();
        fs::write(root.join(".seed-core/partial"), b"partial").unwrap();
        private_root(t.path()).unwrap();
        assert!(!root.join("core/partial").exists());
        assert_eq!(
            fs::read(root.join("config/BepInEx.cfg")).unwrap(),
            b"private"
        );
    }
}
