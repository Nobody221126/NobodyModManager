mod paint;
// Native launcher UI. Game and package operations live in the library.
use nobody_mod_manager::{
    import_mod, launch, list_mods, load_settings, log_path, save_settings, ModStatus, Settings,
};
use std::{
    ffi::{c_void, OsString},
    mem::{size_of, zeroed},
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    sync::atomic::{AtomicBool, Ordering},
};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    Graphics::Gdi::{
        CreateFontIndirectW, DeleteObject, GetStockObject, InvalidateRect, UpdateWindow,
        COLOR_BTNFACE,
    },
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        Controls::{
            Dialogs::{CommDlgExtendedError, GetOpenFileNameW, OPENFILENAMEW},
            *,
        },
        HiDpi::GetDpiForSystem,
        Input::KeyboardAndMouse::{GetCapture, GetFocus, ReleaseCapture, SetCapture, SetFocus},
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass, ShellExecuteW},
        WindowsAndMessaging::*,
    },
};
#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmSetWindowAttribute(hwnd: HWND, attribute: u32, value: *const c_void, size: u32) -> i32;
}
// DWMWA_USE_IMMERSIVE_DARK_MODE, available on supported Windows versions.
const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;

type Hwnd = HWND;
type Wparam = WPARAM;
type Lparam = LPARAM;
type Lresult = LRESULT;

const ID_BROWSE: usize = 101;
const ID_PLAY: usize = 102;
const ID_LOG: usize = 103;
const ID_ADD: usize = 104;
const ID_LIST: usize = 105;
const ID_SEARCH: usize = 106;
const ID_FILTER: usize = 107;
const ID_MINIMIZE: usize = 108;
const ID_MAXIMIZE: usize = 109;
const ID_CLOSE: usize = 110;
const WM_MOD_CHANGED: u32 = WM_APP + 1;
static UPDATING_LIST: AtomicBool = AtomicBool::new(false);
static APP_BUSY: AtomicBool = AtomicBool::new(false);
thread_local! {
    static PENDING_CHANGES: std::cell::RefCell<Vec<(String, bool)>> = const { std::cell::RefCell::new(Vec::new()) };
    static VISIBLE_IDS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    static PRESSED_CHECKBOX: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

struct Row {
    id: String,
    available: bool,
    name: String,
    plugin_name: Option<String>,
    version: String,
}
struct App {
    home: PathBuf,
    settings: Settings,
    load_failed: bool,
    rows: Vec<Row>,
    visible: Vec<usize>,
    selected: Option<String>,
    search: Hwnd,
    filter: Hwnd,
    filter_index: isize,
    browse_button: Hwnd,
    play_button: Hwnd,
    add_button: Hwnd,
    log_button: Hwnd,
    path: Hwnd,
    status: Hwnd,
    caption_buttons: [Hwnd; 3],
    list: Hwnd,
    hwnd: Hwnd,
    dpi: i32,
    assets: paint::Assets,
    font: *mut c_void,
    owns_font: bool,
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn wide_path(p: &Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain(Some(0)).collect()
}
fn pw(s: &[u16]) -> *const u16 {
    s.as_ptr()
}
unsafe fn set_text(hwnd: Hwnd, text: &str) {
    unsafe {
        SetWindowTextW(hwnd, pw(&wide(text)));
    }
}
fn game_valid(p: Option<&PathBuf>) -> bool {
    p.is_some_and(|p| {
        p.is_absolute()
            && p.is_file()
            && p.file_name()
                .is_some_and(|n| n.eq_ignore_ascii_case("Nobody.exe"))
    })
}
fn row_state(enabled: bool, available: bool) -> &'static str {
    if !available {
        "Missing package"
    } else if enabled {
        "Enabled"
    } else {
        "Disabled"
    }
}

unsafe fn pick_file(
    hwnd: Hwnd,
    filter_text: &str,
    title_text: &str,
) -> Result<Option<PathBuf>, String> {
    let mut buffer = vec![0u16; 32768];
    let filter: Vec<u16> = filter_text.encode_utf16().collect();
    let title = wide(title_text);
    let mut ofn: OPENFILENAMEW = unsafe { zeroed() };
    ofn.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = hwnd;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.nFilterIndex = 1;
    ofn.lpstrFile = buffer.as_mut_ptr();
    ofn.nMaxFile = buffer.len() as u32;
    ofn.lpstrTitle = title.as_ptr();
    ofn.Flags = 0x00001000 | 0x00000800 | 0x00080000;
    if unsafe { GetOpenFileNameW(&mut ofn) } == 0 {
        let err = unsafe { CommDlgExtendedError() };
        return if err != 0 {
            Err(format!("Could not open file picker (error {err:#x})."))
        } else {
            Ok(None)
        };
    }
    let len = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
    Ok(Some(PathBuf::from(OsString::from_wide(&buffer[..len]))))
}

fn row_matches(row: &Row, enabled: bool, query: &str, filter: isize) -> bool {
    let matches = query.is_empty()
        || row.name.to_lowercase().contains(query)
        || row.id.to_lowercase().contains(query)
        || row
            .plugin_name
            .as_deref()
            .unwrap_or("")
            .to_lowercase()
            .contains(query);
    matches
        && match filter {
            1 => row.available && enabled,
            2 => row.available && !enabled,
            3 => !row.available,
            _ => true,
        }
}
fn queued_change(ids: &[String], index: usize, checked: bool) -> Option<(String, bool)> {
    ids.get(index).map(|id| (id.clone(), checked))
}

impl App {
    unsafe fn control(
        &self,
        class: &str,
        text: &str,
        style: u32,
        id: usize,
        [x, y, width, height]: [i32; 4],
    ) -> Hwnd {
        let s = |v: i32| v * self.dpi / 96;
        unsafe {
            let h = CreateWindowExW(
                0,
                pw(&wide(class)),
                pw(&wide(text)),
                WS_CHILD | WS_VISIBLE | style,
                s(x),
                s(y),
                s(width),
                s(height),
                self.hwnd,
                id as *mut c_void,
                GetModuleHandleW(null()),
                null(),
            );
            SendMessageW(h, WM_SETFONT, self.font as usize, 1);
            h
        }
    }
    unsafe fn status(&self, text: &str) {
        unsafe {
            set_text(self.status, text);
            ShowWindow(
                self.status,
                if text.is_empty() { SW_HIDE } else { SW_SHOWNA },
            );
        }
    }
    unsafe fn refresh_path(&self) {
        let text = self
            .settings
            .game_exe
            .as_ref()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| "No game selected. Browse to Nobody.exe.".to_string());
        unsafe {
            set_text(self.path, &text);
        }
    }
    unsafe fn persist(&self) -> bool {
        if self.load_failed {
            unsafe {
                self.status("Settings could not be loaded. Resolve the error and restart before changing settings.");
            }
            return false;
        }
        match save_settings(&self.home, &self.settings) {
            Ok(()) => true,
            Err(e) => {
                unsafe {
                    self.status(&format!("Could not save settings: {e}. Change reverted."));
                }
                false
            }
        }
    }
    unsafe fn browse_selected(&mut self, selected: PathBuf) {
        if !game_valid(Some(&selected)) {
            unsafe {
                self.status("Select an existing Nobody.exe file.");
            }
            return;
        }
        let old = self.settings.game_exe.replace(selected);
        if unsafe { self.persist() } {
            unsafe {
                self.status("Game path saved.");
            }
        } else {
            self.settings.game_exe = old;
        }
        unsafe {
            self.refresh_path();
        }
    }
    unsafe fn refresh_mods(&mut self) -> Result<(), String> {
        let mods = list_mods(&self.home)?;
        self.rows = mods
            .into_iter()
            .map(|m: ModStatus| Row {
                id: m.id,
                name: m.name,
                plugin_name: m.plugin_name,
                version: m.version,
                available: m.available,
            })
            .collect();
        unsafe {
            self.rebuild_list();
        }
        Ok(())
    }
    unsafe fn rebuild_list(&mut self) {
        let length = unsafe { GetWindowTextLengthW(self.search) }.max(0) as usize;
        let mut text = vec![0u16; length + 1];
        unsafe {
            GetWindowTextW(self.search, text.as_mut_ptr(), text.len() as i32);
        }
        let query = String::from_utf16_lossy(&text[..length]).to_lowercase();
        let filter = self.filter_index;
        self.visible = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| {
                row_matches(row, self.settings.enabled.contains(&row.id), &query, filter)
            })
            .map(|(i, _)| i)
            .collect();
        if !self
            .selected
            .as_ref()
            .is_some_and(|id| self.visible.iter().any(|&i| &self.rows[i].id == id))
        {
            self.selected = self.visible.first().map(|&i| self.rows[i].id.clone());
        }
        VISIBLE_IDS.with(|ids| {
            *ids.borrow_mut() = self
                .visible
                .iter()
                .map(|&i| self.rows[i].id.clone())
                .collect()
        });
        unsafe {
            UPDATING_LIST.store(true, Ordering::Relaxed);
            SendMessageW(self.list, LVM_DELETEALLITEMS, 0, 0);
            for (index, &row_index) in self.visible.iter().enumerate() {
                let row = &self.rows[row_index];
                let enabled = self.settings.enabled.contains(&row.id);
                let mut name = wide(&row.name);
                let mut item: LVITEMW = zeroed();
                item.mask = LVIF_TEXT;
                item.iItem = index as i32;
                item.pszText = name.as_mut_ptr();
                SendMessageW(self.list, LVM_INSERTITEMW, 0, &item as *const _ as isize);
                for (column, text) in [
                    (1, row.version.as_str()),
                    (2, row_state(enabled, row.available)),
                ] {
                    let mut text = wide(text);
                    let mut sub: LVITEMW = zeroed();
                    sub.iSubItem = column;
                    sub.pszText = text.as_mut_ptr();
                    SendMessageW(
                        self.list,
                        LVM_SETITEMTEXTW,
                        index,
                        &sub as *const _ as isize,
                    );
                }
                self.set_checkbox(index, enabled);
                if self.selected.as_deref() == Some(&row.id) {
                    let mut selected: LVITEMW = zeroed();
                    selected.stateMask = LVIS_SELECTED | LVIS_FOCUSED;
                    selected.state = selected.stateMask;
                    SendMessageW(
                        self.list,
                        LVM_SETITEMSTATE,
                        index,
                        &selected as *const _ as isize,
                    );
                }
            }
            UPDATING_LIST.store(false, Ordering::Relaxed);
            InvalidateRect(self.hwnd, null(), 0);
        }
    }
    unsafe fn set_checkbox(&self, index: usize, checked: bool) {
        let mut item: LVITEMW = unsafe { zeroed() };
        item.stateMask = LVIS_STATEIMAGEMASK;
        item.state = if checked { 2 << 12 } else { 1 << 12 };
        unsafe {
            SendMessageW(
                self.list,
                LVM_SETITEMSTATE,
                index,
                &item as *const _ as isize,
            );
        }
    }
    unsafe fn import_selected(&mut self, source: PathBuf) {
        match import_mod(&self.home, &source) {
            Ok(m) => match unsafe { self.refresh_mods() } {
                Ok(()) => unsafe {
                    self.status(&format!("Imported {}. Check it to enable it.", m.name));
                },
                Err(e) => unsafe {
                    self.status(&format!(
                        "Mod imported, but catalog could not be refreshed: {e}"
                    ));
                },
            },
            Err(e) => unsafe {
                self.status(&format!("Could not add mod: {e}"));
            },
        }
    }
    unsafe fn toggle(&mut self, id: &str, checked: bool) {
        let Some(row) = self.rows.iter().find(|row| row.id == id) else {
            return;
        };
        let previously = self.settings.enabled.contains(id);
        if checked == previously {
            unsafe {
                self.rebuild_list();
            }
            return;
        }
        if checked && !row.available {
            unsafe {
                self.status("Package is missing. Install it before enabling this mod.");
                self.rebuild_list();
            }
            return;
        }
        if checked {
            self.settings.enabled.insert(id.to_owned());
        } else {
            self.settings.enabled.remove(id);
        }
        if unsafe { self.persist() } {
            unsafe {
                self.status("Mod selection saved. Changes apply on the next game launch.");
            }
        } else if previously {
            self.settings.enabled.insert(id.to_owned());
        } else {
            self.settings.enabled.remove(id);
        }
        unsafe {
            self.rebuild_list();
        }
    }
    unsafe fn play(&self) {
        if self.load_failed {
            unsafe {
                self.status(
                    "Settings could not be loaded. Resolve the error and restart before playing.",
                );
            }
            return;
        }
        if !game_valid(self.settings.game_exe.as_ref()) {
            unsafe {
                self.status("Choose a valid Nobody.exe before playing.");
            }
            return;
        }
        match launch(&self.home, &self.settings) {
            Ok(_) => unsafe {
                self.status("Game launched. The manager will stay open.");
            },
            Err(e) => unsafe {
                self.status(&format!("Launch failed: {e}"));
            },
        }
    }
    unsafe fn open_log(&self) {
        let path = self.settings.game_exe.as_deref().and_then(log_path);
        match path.filter(|p| p.is_file()) {
            Some(path) => {
                let result = unsafe {
                    ShellExecuteW(
                        self.hwnd,
                        pw(&wide("open")),
                        pw(&wide_path(&path)),
                        null(),
                        null(),
                        1,
                    )
                };
                if result as isize <= 32 {
                    unsafe {
                        self.status(&format!(
                            "Could not open log (Windows error {}).",
                            result as isize
                        ));
                    }
                } else {
                    unsafe {
                        self.status("Opened the game log.");
                    }
                }
            }
            None => unsafe {
                self.status("No game log found yet. Launch the game first.");
            },
        }
    }
    unsafe fn create_controls(&mut self) {
        unsafe {
            // Caption actions remain real buttons, so keyboard and accessibility clients can invoke them.
            for (index, (id, text)) in [
                (ID_MINIMIZE, "Minimize"),
                (ID_MAXIMIZE, "Maximize"),
                (ID_CLOSE, "Close"),
            ]
            .into_iter()
            .enumerate()
            {
                self.caption_buttons[index] =
                    self.control("BUTTON", text, BS_OWNERDRAW as u32, id, [0, 0, 49, 43]);
            }
            self.play_button = self.control(
                "BUTTON",
                "Play",
                WS_TABSTOP | BS_OWNERDRAW as u32,
                ID_PLAY,
                [0, 0, 100, 30],
            );
            self.path = self.control(
                "EDIT",
                "",
                WS_TABSTOP | ES_READONLY as u32 | ES_AUTOHSCROLL as u32,
                0,
                [0, 0, 100, 26],
            );
            self.browse_button = self.control(
                "BUTTON",
                "Browse...",
                WS_TABSTOP | BS_OWNERDRAW as u32,
                ID_BROWSE,
                [0, 0, 100, 30],
            );
            self.add_button = self.control(
                "BUTTON",
                "+  Add Mod...",
                WS_TABSTOP | BS_OWNERDRAW as u32,
                ID_ADD,
                [0, 0, 100, 30],
            );
            self.search = self.control(
                "EDIT",
                "",
                WS_TABSTOP | ES_AUTOHSCROLL as u32 | WS_BORDER,
                ID_SEARCH,
                [0, 0, 100, 26],
            );
            SendMessageW(
                self.search,
                EM_SETMARGINS,
                EC_LEFTMARGIN as usize,
                (28 * self.dpi / 96) as isize,
            );
            SetWindowSubclass(self.search, Some(search_proc), 1, self.dpi as usize);
            self.filter = self.control(
                "BUTTON",
                "All states  ▾",
                WS_TABSTOP | BS_OWNERDRAW as u32,
                ID_FILTER,
                [0, 0, 100, 44],
            );
            self.list = self.control(
                "SysListView32",
                "",
                WS_TABSTOP
                    | WS_VSCROLL
                    | LVS_REPORT
                    | LVS_OWNERDRAWFIXED
                    | LVS_NOCOLUMNHEADER
                    | LVS_SINGLESEL
                    | LVS_SHOWSELALWAYS,
                ID_LIST,
                [0, 0, 100, 100],
            );
            SetWindowSubclass(self.list, Some(list_proc), 1, self.dpi as usize);
            SendMessageW(
                self.list,
                LVM_SETEXTENDEDLISTVIEWSTYLE,
                0,
                (LVS_EX_CHECKBOXES | LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER) as isize,
            );
            SendMessageW(self.list, LVM_SETBKCOLOR, 0, paint::BG as isize);
            SendMessageW(self.list, LVM_SETTEXTBKCOLOR, 0, paint::BG as isize);
            SendMessageW(self.list, LVM_SETTEXTCOLOR, 0, paint::TEXT as isize);
            for (index, caption) in ["MOD", "VERSION", "STATE"].into_iter().enumerate() {
                let mut caption = wide(caption);
                let mut column: LVCOLUMNW = zeroed();
                column.mask = LVCF_TEXT | LVCF_WIDTH;
                column.cx = 100;
                column.pszText = caption.as_mut_ptr();
                SendMessageW(
                    self.list,
                    LVM_INSERTCOLUMNW,
                    index,
                    &column as *const _ as isize,
                );
            }
            self.log_button = self.control(
                "BUTTON",
                "Open log",
                WS_TABSTOP | BS_OWNERDRAW as u32,
                ID_LOG,
                [0, 0, 100, 30],
            );
            self.status = self.control("STATIC", "", 0, 0, [0, 0, 100, 25]);
            ShowWindow(self.status, SW_HIDE);
            self.refresh_path();
            self.layout();
        }
    }
    unsafe fn layout(&self) {
        unsafe {
            let l = Layout::new(self);
            let place = |hwnd, r: windows_sys::Win32::Foundation::RECT| {
                MoveWindow(
                    hwnd,
                    r.left,
                    r.top,
                    (r.right - r.left).max(1),
                    (r.bottom - r.top).max(1),
                    1,
                );
            };
            for (index, button) in self.caption_buttons.iter().enumerate() {
                place(
                    *button,
                    windows_sys::Win32::Foundation::RECT {
                        left: l.w - 1 - (3 - index as i32) * 49 * self.dpi / 96,
                        top: 1,
                        right: l.w - 1 - (2 - index as i32) * 49 * self.dpi / 96,
                        bottom: l.caption,
                    },
                );
            }
            place(self.play_button, l.play);
            place(self.browse_button, l.browse);
            let mut path_edit = l.path;
            let inset = 12 * self.dpi / 96;
            let height = 22 * self.dpi / 96;
            path_edit.left += inset;
            path_edit.right -= inset;
            path_edit.top += ((l.path.bottom - l.path.top - height) / 2).max(0);
            path_edit.bottom = path_edit.top + height.min(l.path.bottom - l.path.top);
            place(self.path, path_edit);
            place(self.add_button, l.add);
            place(self.search, l.search);
            place(self.filter, l.filter);
            place(self.list, l.list);
            place(self.log_button, l.log);
            place(self.status, l.status);
            paint::shape_window(self.play_button);
            paint::shape_window(self.add_button);
            paint::shape_window(self.browse_button);
            paint::shape_window(self.filter);
            paint::shape_window(self.log_button);
            SendMessageW(self.list, LVM_SETCOLUMNWIDTH, 0, l.col1 as isize);
            SendMessageW(self.list, LVM_SETCOLUMNWIDTH, 1, l.col2 as isize);
            let state_width = l.native_state_width(GetSystemMetrics(SM_CXVSCROLL));
            SendMessageW(self.list, LVM_SETCOLUMNWIDTH, 2, state_width as isize);
            InvalidateRect(self.hwnd, null(), 1);
        }
    }
}

// All child positions and corresponding painted regions share this geometry.
struct Layout {
    w: i32,
    h: i32,
    caption: i32,
    hero: i32,
    body: i32,
    footer: i32,
    split: i32,
    margin: i32,
    header: windows_sys::Win32::Foundation::RECT,
    play: windows_sys::Win32::Foundation::RECT,
    browse: windows_sys::Win32::Foundation::RECT,
    path: windows_sys::Win32::Foundation::RECT,
    add: windows_sys::Win32::Foundation::RECT,
    search: windows_sys::Win32::Foundation::RECT,
    filter: windows_sys::Win32::Foundation::RECT,
    list: windows_sys::Win32::Foundation::RECT,
    log: windows_sys::Win32::Foundation::RECT,
    status: windows_sys::Win32::Foundation::RECT,
    col1: i32,
    col2: i32,
}
impl Layout {
    fn native_state_width(&self, scrollbar: i32) -> i32 {
        // The owner draws across the viewport. Reserve the vertical scrollbar in the
        // native columns so inserting more mods cannot also expose a horizontal bar.
        (self.list.right - self.list.left - self.col1 - self.col2 - scrollbar).max(1)
    }

    unsafe fn new(app: &App) -> Self {
        let mut rect = unsafe { zeroed::<windows_sys::Win32::Foundation::RECT>() };
        unsafe {
            GetClientRect(app.hwnd, &mut rect);
        }
        Self::for_client(rect.right, rect.bottom, app.dpi)
    }
    fn for_client(w: i32, h: i32, dpi: i32) -> Self {
        let (w, h) = (w.max(1), h.max(1));
        let s = |n: i32| n * dpi / 96;
        // Compress the upper regions on short screens while preserving usable body space.
        let caption = 1 + s(43);
        let hero_height = s(290).min((h * 29 / 100).max(s(95)));
        let hero = caption + hero_height;
        let path_h = s(79).min((h * 9 / 100).max(s(48)));
        let body = hero + path_h;
        let footer = (h - 1 - s(67)).max(body + s(120));
        let margin = 1 + s(40).min(w / 35).max(s(12));
        let split = (1 + ((w - 2) * 168 + 134) / 268).clamp(w / 2, w - s(220).min(w / 3));
        let left = margin;
        let right = split - s(27).min(margin);
        let lw = (right - left).max(s(100));
        let button_h = s(44).min((path_h - s(8)).max(s(24)));
        let tools_y = body + s(29).min((footer - body) / 12);
        let fw = s(133).min(lw / 3);
        let sw = s(230).min((lw - fw - s(12)).max(s(55)));
        // Switch before the search field would reach the Add button.
        let wrap = right - fw - s(12) - sw < left + s(90 + 142 + 12);
        let search_y = tools_y + if wrap { button_h + s(8) } else { 0 };
        let table_y = search_y + button_h + s(22).min((footer - body) / 20);
        let head_h = s(41).min((footer - table_y) / 4).max(s(20));
        let rect = |x: i32, y: i32, width: i32, height: i32| windows_sys::Win32::Foundation::RECT {
            left: x,
            top: y,
            right: x + width.max(1),
            bottom: y + height.max(1),
        };
        let col2 = s(125).min(lw / 5);
        let col3 = s(128).min(lw / 5);
        let col1 = (lw - col2 - col3 - s(1)).max(s(45));
        Self {
            w,
            h,
            caption,
            hero,
            body,
            footer,
            split,
            margin,
            col1,
            col2,
            header: rect(left, table_y, lw, head_h - 1),
            play: rect(
                w - margin - s(192),
                hero - s(99).min(hero_height * 2 / 3),
                s(192).min(w / 4),
                s(64).min(hero_height / 2),
            ),
            browse: rect(
                w - margin - s(125),
                hero + (path_h - button_h) / 2,
                s(125),
                button_h,
            ),
            path: rect(
                margin + s(186),
                hero + (path_h - button_h) / 2,
                (w - 2 * margin - s(325)).max(s(40)),
                button_h,
            ),
            add: rect(left + s(87), tools_y, s(146), button_h),
            search: rect(right - fw - s(12) - sw, search_y, sw, button_h),
            filter: rect(right - fw, search_y, fw, button_h),
            list: rect(
                left + 1,
                table_y + head_h - 1,
                lw - 2,
                (footer - table_y - head_h - s(8)).max(s(35)),
            ),
            log: rect(w - margin - s(114), footer + s(14), s(114), s(40)),
            status: rect(
                left,
                footer + s(40),
                (w - 2 * margin - s(125)).max(s(60)),
                s(22),
            ),
        }
    }
}

// Detail fields share one geometry calculation with paint and its compact-size tests.
struct DetailLayout {
    title_y: i32,
    title_h: i32,
    image_y: i32,
    image_h: i32,
    description_y: i32,
    label_offsets: [i32; 2],
    field_offset: i32,
    field_h: i32,
}
impl DetailLayout {
    fn new(layout: &Layout, dpi: i32) -> Self {
        let s = |v| v * dpi / 96;
        let compact = layout.footer - layout.body < s(320);
        let title_y = layout.body + if compact { s(10) } else { s(24) };
        let title_h = if compact { s(30) } else { s(43) };
        let image_y = layout.body + if compact { s(47) } else { s(84) };
        let reserve = if compact { s(118) } else { s(184) };
        let image_h = s(249).min((layout.footer - image_y - reserve).max(0));
        let description_y = image_y + image_h + if compact { 0 } else { s(8) };
        Self {
            title_y,
            title_h,
            image_y,
            image_h,
            description_y,
            label_offsets: if compact {
                [s(24), s(73)]
            } else {
                [s(38), s(115)]
            },
            field_offset: if compact { s(16) } else { s(22) },
            field_h: if compact { s(28) } else { s(39) },
        }
    }
}

// The native state-image hit area does not cover the taller owner-drawn checkbox.
// Own mouse presses in the displayed rectangle; Space remains native ListView behavior.
unsafe fn checkbox_at(hwnd: HWND, lp: LPARAM, dpi: i32) -> Option<(usize, String)> {
    let point = windows_sys::Win32::Foundation::POINT {
        x: (lp as u16 as i16) as i32,
        y: ((lp >> 16) as u16 as i16) as i32,
    };
    let mut hit: LVHITTESTINFO = unsafe { zeroed() };
    hit.pt = point;
    let index = unsafe { SendMessageW(hwnd, LVM_HITTEST, 0, &mut hit as *mut _ as isize) };
    if index < 0 {
        return None;
    }
    let mut row: windows_sys::Win32::Foundation::RECT = unsafe { zeroed() };
    row.left = LVIR_BOUNDS as i32;
    if unsafe {
        SendMessageW(
            hwnd,
            LVM_GETITEMRECT,
            index as usize,
            &mut row as *mut _ as isize,
        )
    } == 0
    {
        return None;
    }
    let c = paint::checkbox_rect(row, dpi);
    if point.x < c.left || point.x >= c.right || point.y < c.top || point.y >= c.bottom {
        return None;
    }
    VISIBLE_IDS.with(|ids| {
        ids.borrow()
            .get(index as usize)
            .cloned()
            .map(|guid| (index as usize, guid))
    })
}

unsafe extern "system" fn list_proc(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
    id: usize,
    data: usize,
) -> LRESULT {
    unsafe {
        match msg {
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
                if let Some((index, guid)) = checkbox_at(hwnd, lp, data as i32) {
                    SetFocus(hwnd);
                    let mut selected: LVITEMW = zeroed();
                    selected.stateMask = LVIS_SELECTED | LVIS_FOCUSED;
                    selected.state = selected.stateMask;
                    SendMessageW(
                        hwnd,
                        LVM_SETITEMSTATE,
                        index,
                        &selected as *const _ as isize,
                    );
                    PRESSED_CHECKBOX.with(|pressed| *pressed.borrow_mut() = Some(guid));
                    SetCapture(hwnd);
                    return 0;
                }
            }
            WM_LBUTTONUP => {
                let pressed = PRESSED_CHECKBOX.with(|p| p.borrow_mut().take());
                if let Some(guid) = pressed {
                    let hit = checkbox_at(hwnd, lp, data as i32);
                    if GetCapture() == hwnd {
                        ReleaseCapture();
                    }
                    if let Some((index, current_guid)) = hit {
                        if current_guid == guid {
                            let state = SendMessageW(
                                hwnd,
                                LVM_GETITEMSTATE,
                                index,
                                LVIS_STATEIMAGEMASK as isize,
                            );
                            if state == 0x1000 || state == 0x2000 {
                                PENDING_CHANGES.with(|pending| {
                                    pending.borrow_mut().push((guid, state == 0x1000))
                                });
                                PostMessageW(GetParent(hwnd), WM_MOD_CHANGED, 0, 0);
                            }
                        }
                    }
                    return 0;
                }
            }
            WM_CAPTURECHANGED | WM_CANCELMODE => {
                PRESSED_CHECKBOX.with(|p| {
                    p.borrow_mut().take();
                });
            }
            WM_NCDESTROY => {
                PRESSED_CHECKBOX.with(|p| {
                    p.borrow_mut().take();
                });
                RemoveWindowSubclass(hwnd, Some(list_proc), id);
            }
            _ => {}
        }
        DefSubclassProc(hwnd, msg, wp, lp)
    }
}

unsafe extern "system" fn search_proc(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
    id: usize,
    data: usize,
) -> LRESULT {
    unsafe {
        let result = DefSubclassProc(hwnd, msg, wp, lp);
        if msg == WM_PAINT {
            paint::search_decoration(hwnd, data as i32, GetWindowTextLengthW(hwnd) == 0);
        }
        if msg == WM_NCDESTROY {
            RemoveWindowSubclass(hwnd, Some(search_proc), id);
        }
        result
    }
}

unsafe extern "system" fn window_proc(hwnd: Hwnd, msg: u32, wp: Wparam, lp: Lparam) -> Lresult {
    let app = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut App };
    match msg {
        // Keep WS_OVERLAPPEDWINDOW semantics while painting our own caption.
        WM_NCCALCSIZE => {
            if unsafe { IsZoomed(hwnd) } != 0 && wp != 0 {
                // Maximized outer bounds include the invisible resize frame.
                let params = unsafe { &mut *(lp as *mut NCCALCSIZE_PARAMS) };
                let x = unsafe {
                    GetSystemMetrics(SM_CXSIZEFRAME) + GetSystemMetrics(SM_CXPADDEDBORDER)
                };
                let y = unsafe {
                    GetSystemMetrics(SM_CYSIZEFRAME) + GetSystemMetrics(SM_CXPADDEDBORDER)
                };
                params.rgrc[0].left += x;
                params.rgrc[0].right -= x;
                params.rgrc[0].top += y;
                params.rgrc[0].bottom -= y;
            }
            0
        }
        WM_NCHITTEST if !app.is_null() => {
            let mut r = unsafe { zeroed::<windows_sys::Win32::Foundation::RECT>() };
            unsafe {
                GetWindowRect(hwnd, &mut r);
            }
            let x = (lp as u32 as u16 as i16) as i32 - r.left;
            let y = ((lp as u32 >> 16) as u16 as i16) as i32 - r.top;
            let border = (8 * unsafe { (*app).dpi } / 96).max(1);
            let (left, right, top, bottom) = (
                x < border,
                x >= r.right - r.left - border,
                y < border,
                y >= r.bottom - r.top - border,
            );
            if unsafe { IsZoomed(hwnd) } == 0 {
                if top && left {
                    return HTTOPLEFT as isize;
                }
                if top && right {
                    return HTTOPRIGHT as isize;
                }
                if bottom && left {
                    return HTBOTTOMLEFT as isize;
                }
                if bottom && right {
                    return HTBOTTOMRIGHT as isize;
                }
                if left {
                    return HTLEFT as isize;
                }
                if right {
                    return HTRIGHT as isize;
                }
                if top {
                    return HTTOP as isize;
                }
                if bottom {
                    return HTBOTTOM as isize;
                }
            }
            if y < 1 + 43 * unsafe { (*app).dpi } / 96
                && x < r.right - r.left - 147 * unsafe { (*app).dpi } / 96
            {
                return HTCAPTION as isize;
            }
            HTCLIENT as isize
        }
        WM_NOTIFY if lp != 0 => {
            let header = unsafe { &*(lp as *const NMHDR) };
            if header.idFrom == ID_LIST
                && header.code == LVN_ITEMCHANGED
                && !UPDATING_LIST.load(Ordering::Relaxed)
            {
                let n = unsafe { &*(lp as *const NMLISTVIEW) };
                let old = n.uOldState & LVIS_STATEIMAGEMASK;
                let new = n.uNewState & LVIS_STATEIMAGEMASK;
                if n.iItem >= 0 && old != new && (new == 0x1000 || new == 0x2000) {
                    VISIBLE_IDS.with(|ids| {
                        if let Some(change) =
                            queued_change(&ids.borrow(), n.iItem as usize, new == 0x2000)
                        {
                            PENDING_CHANGES.with(|pending| pending.borrow_mut().push(change));
                        }
                    });
                    unsafe {
                        PostMessageW(hwnd, WM_MOD_CHANGED, 0, 0);
                    }
                }
                if n.iItem >= 0
                    && n.uNewState & LVIS_SELECTED != 0
                    && !app.is_null()
                    && !APP_BUSY.load(Ordering::Relaxed)
                {
                    let id = VISIBLE_IDS.with(|ids| ids.borrow().get(n.iItem as usize).cloned());
                    unsafe {
                        (*app).selected = id;
                        InvalidateRect(hwnd, null(), 0);
                        InvalidateRect(header.hwndFrom, null(), 0);
                    }
                }
            }
            0
        }
        WM_MOD_CHANGED if !app.is_null() => {
            if APP_BUSY.swap(true, Ordering::Relaxed) {
                return 0;
            }
            loop {
                let change = PENDING_CHANGES.with(|p| {
                    let mut p = p.borrow_mut();
                    if p.is_empty() {
                        None
                    } else {
                        Some(p.remove(0))
                    }
                });
                let Some((id, checked)) = change else {
                    break;
                };
                unsafe {
                    (&mut *app).toggle(&id, checked);
                }
            }
            APP_BUSY.store(false, Ordering::Relaxed);
            0
        }
        WM_GETMINMAXINFO if !app.is_null() => {
            let info = unsafe { &mut *(lp as *mut MINMAXINFO) };
            let dpi = unsafe { (*app).dpi };
            let mut area: windows_sys::Win32::Foundation::RECT = unsafe { zeroed() };
            let has_area = unsafe {
                SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut area as *mut _ as *mut c_void, 0)
            } != 0;
            info.ptMinTrackSize.x = (680 * dpi / 96).min(if has_area {
                area.right - area.left
            } else {
                i32::MAX
            });
            info.ptMinTrackSize.y = (520 * dpi / 96).min(if has_area {
                area.bottom - area.top
            } else {
                i32::MAX
            });
            0
        }
        WM_SIZE if !app.is_null() => {
            unsafe {
                (&*app).layout();
            }
            0
        }
        WM_PAINT if !app.is_null() => {
            unsafe {
                paint::paint(&*app);
            }
            0
        }
        WM_MEASUREITEM if wp == ID_LIST && lp != 0 => {
            unsafe {
                (*(lp as *mut MEASUREITEMSTRUCT)).itemHeight = if app.is_null() {
                    61
                } else {
                    (61 * (*app).dpi / 96) as u32
                };
            }
            1
        }
        WM_DRAWITEM if lp != 0 => {
            unsafe {
                let item = &*(lp as *const DRAWITEMSTRUCT);
                if item.CtlID as usize == ID_LIST && !app.is_null() {
                    paint::list_item(&*app, item);
                } else {
                    paint::button(item, if app.is_null() { 96 } else { (*app).dpi });
                }
            }
            1
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => unsafe {
            paint::control_color(wp as _, !app.is_null() && lp as HWND == (*app).path)
        },
        WM_COMMAND if !app.is_null() => {
            let id = wp & 0xffff;
            let notification = (wp >> 16) as u32;
            if notification == 0 && matches!(id, ID_MINIMIZE | ID_MAXIMIZE | ID_CLOSE) {
                let command = match id {
                    ID_MINIMIZE => SC_MINIMIZE,
                    ID_CLOSE => SC_CLOSE,
                    _ if unsafe { IsZoomed(hwnd) } != 0 => SC_RESTORE,
                    _ => SC_MAXIMIZE,
                };
                unsafe {
                    SendMessageW(hwnd, WM_SYSCOMMAND, command as usize, 0);
                }
                return 0;
            }
            if !matches!(
                (id, notification),
                (ID_BROWSE | ID_PLAY | ID_LOG | ID_ADD, 0)
                    | (ID_SEARCH, EN_CHANGE)
                    | (ID_FILTER, 0)
            ) || APP_BUSY.swap(true, Ordering::Relaxed)
            {
                return 0;
            }
            match (id, notification) {
                (ID_SEARCH, EN_CHANGE) => unsafe {
                    (&mut *app).rebuild_list();
                },
                (ID_FILTER, 0) => unsafe {
                    let menu = CreatePopupMenu();
                    if !menu.is_null() {
                        for (i, text) in ["All states", "Enabled", "Disabled", "Missing package"]
                            .iter()
                            .enumerate()
                        {
                            AppendMenuW(
                                menu,
                                MF_STRING
                                    | if (*app).filter_index == i as isize {
                                        MF_CHECKED
                                    } else {
                                        0
                                    },
                                i + 1,
                                pw(&wide(text)),
                            );
                        }
                        let mut r = zeroed();
                        GetWindowRect((*app).filter, &mut r);
                        let choice = TrackPopupMenu(
                            menu,
                            TPM_RETURNCMD | TPM_LEFTALIGN,
                            r.left,
                            r.bottom,
                            0,
                            hwnd,
                            null(),
                        );
                        DestroyMenu(menu);
                        if (1..=4).contains(&choice) {
                            (*app).filter_index = choice as isize - 1;
                            let text = ["All states", "Enabled", "Disabled", "Missing package"]
                                [choice as usize - 1];
                            set_text((*app).filter, &format!("{text}  ▾"));
                            (&mut *app).rebuild_list();
                        }
                    }
                },
                (ID_BROWSE, 0) => unsafe {
                    match pick_file(hwnd, "Nobody.exe\0Nobody.exe\0Executables (*.exe)\0*.exe\0All files (*.*)\0*.*\0\0", "Select Nobody.exe") {
                        Ok(Some(path)) => (&mut *app).browse_selected(path),
                        Err(e) => (&*app).status(&e), _ => {}
                    }
                },
                (ID_PLAY, 0) => unsafe {
                    (&*app).play();
                },
                (ID_LOG, 0) => unsafe {
                    (&*app).open_log();
                },
                (ID_ADD, 0) => unsafe {
                    match pick_file(hwnd, "Mod packages (*.dll;*.zip)\0*.dll;*.zip\0DLL files (*.dll)\0*.dll\0ZIP files (*.zip)\0*.zip\0\0", "Add mod") {
                        Ok(Some(path)) => (&mut *app).import_selected(path),
                        Err(e) => (&*app).status(&e), _ => {}
                    }
                },
                _ => {}
            }
            APP_BUSY.store(false, Ordering::Relaxed);
            unsafe {
                PostMessageW(hwnd, WM_MOD_CHANGED, 0, 0);
            }
            0
        }
        WM_DESTROY => {
            unsafe {
                PostQuitMessage(0);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

pub fn run() {
    unsafe {
        SetProcessDPIAware();
        let controls = INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_LISTVIEW_CLASSES,
        };
        if InitCommonControlsEx(&controls) == 0 {
            return;
        }
        let dpi = GetDpiForSystem().max(96) as i32;
        let Some(home) = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
        else {
            MessageBoxW(
                null_mut(),
                pw(&wide("Cannot determine the launcher directory.")),
                pw(&wide("Nobody Mod Manager")),
                0x10,
            );
            return;
        };
        let (settings, load_error) = match load_settings(&home) {
            Ok(s) => (s, None),
            Err(e) => (Settings::default(), Some(e)),
        };
        let height = 1024;
        let instance = GetModuleHandleW(null());
        let class_name = wide("NobodyModManagerWindow");
        let class = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(window_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: null_mut(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_BTNFACE + 1) as usize as *mut c_void,
            lpszMenuName: null(),
            lpszClassName: pw(&class_name),
        };
        if RegisterClassW(&class) == 0 {
            return;
        }
        let mut work_area: windows_sys::Win32::Foundation::RECT = zeroed();
        let has_work_area = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            &mut work_area as *mut _ as *mut c_void,
            0,
        ) != 0;
        let initial_width = (1536 * dpi / 96).min(if has_work_area {
            work_area.right - work_area.left
        } else {
            i32::MAX
        });
        let initial_height = (height * dpi / 96).min(if has_work_area {
            work_area.bottom - work_area.top
        } else {
            i32::MAX
        });
        let default_pos = 0x80000000u32 as i32;
        let initial_x = if has_work_area {
            work_area.left + (work_area.right - work_area.left - initial_width) / 2
        } else {
            default_pos
        };
        let initial_y = if has_work_area {
            work_area.top + (work_area.bottom - work_area.top - initial_height) / 2
        } else {
            default_pos
        };
        let hwnd = CreateWindowExW(
            0,
            pw(&class_name),
            pw(&wide("Nobody Mod Manager")),
            WS_OVERLAPPEDWINDOW,
            initial_x,
            initial_y,
            initial_width,
            initial_height,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if hwnd.is_null() {
            return;
        }
        let dark_mode: i32 = 1;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_mode as *const _ as *const c_void,
            size_of::<i32>() as u32,
        );
        let mut metrics: NONCLIENTMETRICSW = zeroed();
        metrics.cbSize = size_of::<NONCLIENTMETRICSW>() as u32;
        let font = if SystemParametersInfoW(
            SPI_GETNONCLIENTMETRICS,
            metrics.cbSize,
            &mut metrics as *mut _ as *mut c_void,
            0,
        ) != 0
        {
            metrics.lfMessageFont.lfHeight = -16 * dpi / 96;
            let face = wide("Segoe UI Variable Text");
            metrics.lfMessageFont.lfFaceName[..face.len()].copy_from_slice(&face);
            CreateFontIndirectW(&metrics.lfMessageFont)
        } else {
            null_mut()
        };
        let owns_font = !font.is_null();
        let font = if owns_font { font } else { GetStockObject(17) };
        let mut app = Box::new(App {
            assets: paint::Assets::load(&home),
            home,
            settings,
            load_failed: load_error.is_some(),
            rows: Vec::new(),
            visible: Vec::new(),
            selected: None,
            search: null_mut(),
            filter: null_mut(),
            filter_index: 0,
            browse_button: null_mut(),
            play_button: null_mut(),
            add_button: null_mut(),
            log_button: null_mut(),
            path: null_mut(),
            status: null_mut(),
            caption_buttons: [null_mut(); 3],
            list: null_mut(),
            hwnd,
            dpi,
            font,
            owns_font,
        });
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, &mut *app as *mut App as isize);
        app.create_controls();
        let catalog_error = app.refresh_mods().err();
        if let Some(err) = load_error {
            app.status(&format!("Could not load settings: {err}. Resolve the error and restart; existing settings will not be overwritten."));
        } else if let Some(err) = catalog_error {
            app.status(&format!("Could not load mod catalog: {err}"));
        } else if !game_valid(app.settings.game_exe.as_ref()) {
            app.status("Select an existing Nobody.exe to get started.");
        }
        ShowWindow(hwnd, 1);
        // Do not draw keyboard focus on the initial selection until navigation begins.
        SetFocus(hwnd);
        UpdateWindow(hwnd);
        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if IsDialogMessageW(hwnd, &msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        if app.owns_font {
            DeleteObject(app.font);
        }
    }
}

#[cfg(test)]
mod view_tests {
    use super::*;
    fn row() -> Row {
        Row {
            id: "com.example.plugin".into(),
            name: "Friendly".into(),
            plugin_name: Some("Original Name".into()),
            version: "1.0.0".into(),
            available: true,
        }
    }
    #[test]
    fn layout_keeps_toolbar_and_footer_accessible_at_desktop_and_compact_dpi() {
        fn intersects(
            a: windows_sys::Win32::Foundation::RECT,
            b: windows_sys::Win32::Foundation::RECT,
        ) -> bool {
            a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
        }
        for (w, h, dpi) in [(1534, 980, 96), (1020, 750, 144), (666, 510, 96)] {
            let l = Layout::for_client(w, h, dpi);
            assert!(!intersects(l.add, l.search));
            assert!(!intersects(l.add, l.filter));
            assert!(!intersects(l.search, l.filter));
            assert!(l.list.top >= l.header.bottom);
            assert!(l.footer < h && l.log.bottom <= h && l.status.bottom <= h);
        }
        let l = Layout::for_client(1536, 1024, 96);
        assert_eq!((l.caption, l.hero, l.body, l.footer), (44, 334, 413, 956));
        assert_eq!(
            (l.header.left, l.header.top, l.header.right),
            (41, 508, 936)
        );
        assert_eq!((l.path.left, l.path.top), (227, 351));
        assert_eq!(
            (l.split, l.list.top, l.log.left, l.log.top),
            (963, 548, 1381, 970)
        );
        assert_eq!(l.add.top, l.search.top);
        let l = Layout::for_client(666, 510, 96);
        assert!(l.search.top >= l.add.bottom);
    }
    #[test]
    fn details_fit_above_footer_at_minimum_window_sizes() {
        for (w, min_h, max_h, dpi) in [(680, 510, 1024, 96), (1020, 750, 1536, 144)] {
            // Cover both sides of the responsive threshold, not only the endpoints.
            for h in min_h..=max_h {
                let l = Layout::for_client(w, h, dpi);
                let d = DetailLayout::new(&l, dpi);
                let scale = |v| v * dpi / 96;
                assert!(
                    d.title_y + d.title_h <= d.image_y,
                    "title at {w}x{h} dpi {dpi}"
                );
                assert!(
                    d.description_y + scale(22) <= d.description_y + d.label_offsets[0],
                    "description at {w}x{h} dpi {dpi}"
                );
                assert!(
                    d.description_y + d.label_offsets[0] + d.field_offset + d.field_h
                        <= d.description_y + d.label_offsets[1],
                    "fields at {w}x{h} dpi {dpi}"
                );
                assert!(
                    d.description_y + d.label_offsets[1] + d.field_offset + d.field_h <= l.footer,
                    "footer at {w}x{h} dpi {dpi}"
                );
            }
        }
        let d = DetailLayout::new(&Layout::for_client(1536, 1024, 96), 96);
        assert_eq!((d.image_y, d.image_h), (497, 249));
    }
    #[test]
    fn native_columns_fit_even_with_a_vertical_scrollbar() {
        for (w, h, dpi, scrollbar) in [(1536, 1024, 96, 17), (1020, 780, 144, 26)] {
            let layout = Layout::for_client(w, h, dpi);
            let width = layout.list.right - layout.list.left;
            assert!(layout.native_state_width(scrollbar) > 0);
            assert!(
                layout.col1 + layout.col2 + layout.native_state_width(scrollbar)
                    <= width - scrollbar
            );
        }
    }
    #[test]
    fn checkbox_rectangle_tracks_row_position_and_dpi() {
        use windows_sys::Win32::Foundation::RECT;
        for (dpi, top, height) in [(96, 30, 61), (144, 80, 91)] {
            let row = RECT {
                left: 0,
                top,
                right: 500,
                bottom: top + height,
            };
            let c = paint::checkbox_rect(row, dpi);
            assert_eq!(c.left, 15 * dpi / 96);
            assert_eq!(c.right, 34 * dpi / 96);
            assert!(c.top <= top + height / 2 && c.bottom > top + height / 2);
        }
    }
    #[test]
    fn filter_matches_friendly_plugin_and_guid_and_availability() {
        let mut r = row();
        for query in ["friendly", "original", "example"] {
            assert!(row_matches(&r, true, query, 1));
        }
        assert!(!row_matches(&r, true, "original", 2));
        r.available = false;
        assert!(row_matches(&r, true, "example", 3));
        assert!(!row_matches(&r, true, "example", 1));
    }
    #[test]
    fn queued_toggle_retains_identity_after_rebuild_and_preserves_order() {
        let before = vec!["one".into(), "two".into()];
        let queued = [
            queued_change(&before, 1, true).unwrap(),
            queued_change(&before, 1, false).unwrap(),
        ];
        let after = ["two", "one"];
        assert_eq!(after[1], "one");
        assert_eq!(queued, [("two".into(), true), ("two".into(), false)]);
    }
}
