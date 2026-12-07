#![windows_subsystem = "windows"]

use nobody_mod_manager as core;
use serde::Serialize;
use std::{
    ffi::OsString,
    mem::size_of,
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    sync::{Arc, Mutex},
};
use tauri::State;
use windows_sys::Win32::UI::{
    Controls::Dialogs::{
        CommDlgExtendedError, GetOpenFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR,
        OFN_PATHMUSTEXIST, OPENFILENAMEW,
    },
    Shell::ShellExecuteW,
};

struct App {
    home: PathBuf,
    operation: Mutex<()>,
    pending_update: Mutex<Option<core::PreparedUpdate>>,
}

const MOD_PACKAGE_FILTER: &str = "Mod packages\0*.dll;*.zip\0\0";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct View {
    game_exe: Option<String>,
    install_issue: Option<String>,
    log_available: bool,
    mods: Vec<ModView>,
    compatibility: core::CompatibilityReport,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ModView {
    id: String,
    name: String,
    plugin_name: Option<String>,
    version: String,
    available: bool,
    enabled: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UpdatePreview {
    mod_name: String,
    old_version: String,
    new_version: String,
}

fn view(app: &App, settings: &core::Settings) -> Result<View, String> {
    let (mods, compatibility) = core::inspect_mods(&app.home, settings)?;
    let mods = mods
        .into_iter()
        .map(|m| {
            let enabled = settings.enabled.contains(&m.id);
            let available = m.available && m.plugin_name.is_some();
            ModView {
                id: m.id,
                name: m.name,
                plugin_name: m.plugin_name,
                version: m.version,
                available,
                enabled,
            }
        })
        .collect();
    Ok(View {
        game_exe: settings
            .game_exe
            .as_ref()
            .map(|p| p.to_string_lossy().into_owned()),
        install_issue: settings
            .game_exe
            .as_deref()
            .and_then(|game| core::check_game_installation(game).err()),
        log_available: settings
            .game_exe
            .as_deref()
            .and_then(core::log_path)
            .is_some_and(|p| p.is_file()),
        mods,
        compatibility,
    })
}

async fn work<T: Send + 'static>(
    app: Arc<App>,
    f: impl FnOnce(&App) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = app
            .operation
            .lock()
            .map_err(|_| "Launcher operation lock failed".to_string())?;
        f(&app)
    })
    .await
    .map_err(|e| format!("Launcher operation failed: {e}"))?
}

#[tauri::command]
async fn get_view(app: State<'_, Arc<App>>) -> Result<View, String> {
    work(app.inner().clone(), |a| {
        view(a, &core::load_settings(&a.home)?)
    })
    .await
}
#[tauri::command]
async fn choose_game(
    app: State<'_, Arc<App>>,
    window: tauri::WebviewWindow,
) -> Result<Option<View>, String> {
    work(app.inner().clone(), move |a| {
        let mut settings = core::load_settings(&a.home)?;
        let Some(path) = file_dialog(&window, "Select Nobody.exe", "Game executable\0*.exe\0\0")?
        else {
            return Ok(None);
        };
        if !path.is_absolute()
            || !path.is_file()
            || !path
                .file_name()
                .is_some_and(|n| n.eq_ignore_ascii_case("Nobody.exe"))
        {
            return Err("Select an existing Nobody.exe file".into());
        }
        settings.game_exe = Some(path);
        core::save_settings(&a.home, &settings)?;
        view(a, &settings).map(Some)
    })
    .await
}
#[tauri::command]
async fn import_package(
    app: State<'_, Arc<App>>,
    window: tauri::WebviewWindow,
) -> Result<Option<View>, String> {
    work(app.inner().clone(), move |a| {
        let settings = core::load_settings(&a.home)?;
        let Some(path) = file_dialog(&window, "Add mod", MOD_PACKAGE_FILTER)? else {
            return Ok(None);
        };
        core::import_mod(&a.home, &path)?;
        view(a, &settings).map(Some)
    })
    .await
}
#[tauri::command]
async fn preview_update(
    app: State<'_, Arc<App>>,
    window: tauri::WebviewWindow,
    id: String,
) -> Result<Option<UpdatePreview>, String> {
    work(app.inner().clone(), move |a| {
        a.pending_update
            .lock()
            .map_err(|_| "Launcher update lock failed")?
            .take();
        let Some(path) = file_dialog(&window, "Select mod update", MOD_PACKAGE_FILTER)? else {
            return Ok(None);
        };
        let update = core::prepare_update(&a.home, &id, &path)?;
        let preview = UpdatePreview {
            mod_name: update.mod_name.clone(),
            old_version: update.old_version.clone(),
            new_version: update.new_version.clone(),
        };
        a.pending_update
            .lock()
            .map_err(|_| "Launcher update lock failed")?
            .replace(update);
        Ok(Some(preview))
    })
    .await
}
#[tauri::command]
async fn finish_update(app: State<'_, Arc<App>>, apply: bool) -> Result<Option<View>, String> {
    work(app.inner().clone(), move |a| {
        let pending = a
            .pending_update
            .lock()
            .map_err(|_| "Launcher update lock failed")?
            .take();
        if !apply {
            return Ok(None);
        }
        let settings = core::load_settings(&a.home)?;
        core::apply_update(&a.home, pending.ok_or("Select an update first")?)?;
        view(a, &settings).map(Some)
    })
    .await
}
#[tauri::command]
async fn remove_mod(app: State<'_, Arc<App>>, id: String) -> Result<View, String> {
    work(app.inner().clone(), move |a| {
        core::remove_mod(&a.home, &id)?;
        view(a, &core::load_settings(&a.home)?)
    })
    .await
}
#[tauri::command]
async fn set_enabled(app: State<'_, Arc<App>>, id: String, enabled: bool) -> Result<View, String> {
    work(app.inner().clone(), move |a| {
        let settings = core::set_mod_enabled(&a.home, id, enabled)?;
        view(a, &settings)
    })
    .await
}
#[tauri::command]
async fn play(app: State<'_, Arc<App>>) -> Result<u32, String> {
    work(app.inner().clone(), |a| {
        let settings = core::load_settings(&a.home)?;
        core::launch(&a.home, &settings).map(|child| child.id())
    })
    .await
}
#[tauri::command]
async fn open_log(app: State<'_, Arc<App>>) -> Result<(), String> {
    work(app.inner().clone(), |a| {
        let settings = core::load_settings(&a.home)?;
        let path = settings
            .game_exe
            .as_deref()
            .and_then(core::log_path)
            .filter(|p| p.is_file())
            .ok_or("No game log found yet")?;
        let path = wide_path(&path);
        let verb: Vec<u16> = "open\0".encode_utf16().collect();
        // SAFETY: strings are NUL-terminated and live throughout the call; remaining pointers are optional.
        let result =
            unsafe { ShellExecuteW(null_mut(), verb.as_ptr(), path.as_ptr(), null(), null(), 1) };
        if result as isize <= 32 {
            return Err(format!(
                "Could not open log (Windows error {})",
                result as isize
            ));
        }
        Ok(())
    })
    .await
}
fn wide_path(p: &Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain(Some(0)).collect()
}
fn file_dialog(
    window: &tauri::WebviewWindow,
    title: &str,
    filter: &str,
) -> Result<Option<PathBuf>, String> {
    let title: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
    let filter: Vec<u16> = filter.encode_utf16().collect();
    let mut buffer = vec![0u16; 32768];
    // SAFETY: OPENFILENAMEW is a C struct whose zero values are valid defaults.
    let mut dialog: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    dialog.hwndOwner = window
        .hwnd()
        .map_err(|e| format!("Cannot get window handle: {e}"))?
        .0 as _;
    dialog.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    dialog.lpstrFilter = filter.as_ptr();
    dialog.nFilterIndex = 1;
    dialog.lpstrFile = buffer.as_mut_ptr();
    dialog.nMaxFile = buffer.len() as u32;
    dialog.lpstrTitle = title.as_ptr();
    dialog.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_EXPLORER | OFN_NOCHANGEDIR;
    // SAFETY: OPENFILENAMEW and all referenced buffers are valid for the duration of the synchronous dialog.
    if unsafe { GetOpenFileNameW(&mut dialog) } == 0 {
        // SAFETY: reads the current thread's common dialog error immediately after the call.
        let error = unsafe { CommDlgExtendedError() };
        return if error == 0 {
            Ok(None)
        } else {
            Err(format!("Could not open file picker (error {error:#x})"))
        };
    }
    let len = buffer
        .iter()
        .position(|&c| c == 0)
        .ok_or("Invalid file picker result")?;
    Ok(Some(PathBuf::from(OsString::from_wide(&buffer[..len]))))
}
fn main() {
    let home = match std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
    {
        Some(home) => home,
        None => return,
    };
    let app = Arc::new(App {
        home,
        operation: Mutex::new(()),
        pending_update: Mutex::new(None),
    });
    if let Err(error) = tauri::Builder::default()
        .manage(app)
        .invoke_handler(tauri::generate_handler![
            get_view,
            choose_game,
            import_package,
            preview_update,
            finish_update,
            remove_mod,
            set_enabled,
            play,
            open_log
        ])
        .run(tauri::generate_context!())
    {
        eprintln!("Could not start launcher: {error}");
    }
}
