use super::*;
use windows_sys::Win32::{
    Foundation::{COLORREF, POINT, RECT},
    Graphics::Gdi::*,
};

// COLORREF is 0x00bbggrr.
pub const BG: COLORREF = 0x000a0b0c;
pub const TEXT: COLORREF = 0x00d8e8f2;
const PANEL: COLORREF = 0x00101214;
const AMBER: COLORREF = 0x005195f2;
const MUTED: COLORREF = 0x009ba8b5;

unsafe fn fill(dc: HDC, r: RECT, color: COLORREF) {
    unsafe {
        let brush = CreateSolidBrush(color);
        FillRect(dc, &r, brush);
        DeleteObject(brush);
    }
}
unsafe fn label(dc: HDC, text: &str, mut r: RECT, color: COLORREF, flags: u32) {
    unsafe {
        SetTextColor(dc, color);
        SetBkMode(dc, TRANSPARENT as i32);
        let w = wide(text);
        DrawTextW(dc, w.as_ptr(), -1, &mut r, flags | DT_NOPREFIX);
    }
}
pub struct Assets {
    menu: HBITMAP,
    ship: HBITMAP,
}
impl Assets {
    pub unsafe fn load(home: &Path) -> Self {
        unsafe fn load_one(path: &Path) -> HBITMAP {
            unsafe {
                let bmp = LoadImageW(
                    null_mut(),
                    pw(&wide_path(path)),
                    IMAGE_BITMAP,
                    0,
                    0,
                    LR_LOADFROMFILE | LR_CREATEDIBSECTION,
                ) as HBITMAP;
                if bmp.is_null() {
                    return bmp;
                }
                let mut info: BITMAP = zeroed();
                if GetObjectW(
                    bmp,
                    size_of::<BITMAP>() as i32,
                    &mut info as *mut _ as *mut c_void,
                ) == 0
                    || info.bmBitsPixel != 24
                    || info.bmWidth <= 0
                    || info.bmHeight <= 0
                {
                    DeleteObject(bmp);
                    return null_mut();
                }
                bmp
            }
        }
        unsafe {
            Self {
                menu: load_one(&home.join("art/menu.bmp")),
                ship: load_one(&home.join("art/ship-all.bmp")),
            }
        }
    }
}
impl Drop for Assets {
    fn drop(&mut self) {
        unsafe {
            if !self.menu.is_null() {
                DeleteObject(self.menu);
            }
            if !self.ship.is_null() {
                DeleteObject(self.ship);
            }
        }
    }
}
unsafe fn bitmap(dc: HDC, bmp: HBITMAP, rect: RECT) {
    unsafe {
        if bmp.is_null() {
            return;
        }
        let mut info: BITMAP = zeroed();
        if GetObjectW(
            bmp,
            size_of::<BITMAP>() as i32,
            &mut info as *mut _ as *mut c_void,
        ) != 0
        {
            let mem = CreateCompatibleDC(dc);
            if !mem.is_null() {
                let old = SelectObject(mem, bmp);
                SetStretchBltMode(dc, HALFTONE);
                let dw = rect.right - rect.left;
                let dh = rect.bottom - rect.top;
                if dw > 0 && dh > 0 {
                    let (sw, sh) = if i64::from(info.bmWidth) * i64::from(dh)
                        > i64::from(info.bmHeight) * i64::from(dw)
                    {
                        (
                            (i64::from(info.bmHeight) * i64::from(dw) / i64::from(dh)) as i32,
                            info.bmHeight,
                        )
                    } else {
                        (
                            info.bmWidth,
                            (i64::from(info.bmWidth) * i64::from(dh) / i64::from(dw)) as i32,
                        )
                    };
                    StretchBlt(
                        dc,
                        rect.left,
                        rect.top,
                        dw,
                        dh,
                        mem,
                        (info.bmWidth - sw) / 2,
                        (info.bmHeight - sh) / 2,
                        sw,
                        sh,
                        SRCCOPY,
                    );
                }
                SelectObject(mem, old);
                DeleteDC(mem);
            }
        }
    }
}
unsafe fn font(dc: HDC, size: i32, bold: bool, face: &str) -> HGDIOBJ {
    unsafe {
        let mut lf: LOGFONTW = zeroed();
        lf.lfHeight = -size.max(1);
        lf.lfWeight = if bold { 700 } else { 400 };
        let name = wide(face);
        let n = name.len().min(lf.lfFaceName.len());
        lf.lfFaceName[..n].copy_from_slice(&name[..n]);
        let f = CreateFontIndirectW(&lf);
        if !f.is_null() {
            SelectObject(dc, f);
        }
        f
    }
}
unsafe fn frame(dc: HDC, r: RECT, color: COLORREF) {
    unsafe {
        let b = CreateSolidBrush(color);
        FrameRect(dc, &r, b);
        DeleteObject(b);
    }
}
pub unsafe fn paint(app: &App) {
    unsafe {
        let mut ps: PAINTSTRUCT = zeroed();
        let dc = BeginPaint(app.hwnd, &mut ps);
        let l = Layout::new(app);
        let s = |n: i32| n * app.dpi / 96;
        let rect = |x: i32, y: i32, w: i32, h: i32| RECT {
            left: x,
            top: y,
            right: x + w.max(0),
            bottom: y + h.max(0),
        };
        fill(dc, rect(0, 0, l.w, l.h), BG);
        // v7's composited bitmap owns the complete hero background. Older custom
        // artwork remains supported in the right-hand image area.
        let mut menu_info: BITMAP = zeroed();
        let composited = !app.assets.menu.is_null()
            && GetObjectW(
                app.assets.menu,
                size_of::<BITMAP>() as i32,
                &mut menu_info as *mut _ as *mut c_void,
            ) != 0
            && menu_info.bmWidth == 1534
            && (menu_info.bmHeight == 289 || menu_info.bmHeight == 290);
        let hero_height = l.hero - l.caption;
        if composited {
            bitmap(
                dc,
                app.assets.menu,
                rect(1, l.caption, l.w - 2, hero_height - 1),
            );
        } else {
            bitmap(
                dc,
                app.assets.menu,
                rect(l.w * 39 / 100, l.caption, l.w * 61 / 100, hero_height - 1),
            );
        }
        fill(dc, rect(1, 1, l.w - 2, l.caption - 1), 0x00131518);
        fill(dc, rect(1, l.caption - 1, l.w - 2, 1), 0x00272e37);
        let mark = rect(s(22), s(12), s(21), s(21));
        frame(dc, mark, 0x003762ab);
        let caption_font = font(dc, s(13), true, "Bahnschrift SemiCondensed");
        label(dc, "M", mark, AMBER, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        if !caption_font.is_null() {
            SelectObject(dc, app.font);
            DeleteObject(caption_font);
        }
        let caption_font = font(dc, s(14), false, "Segoe UI Variable Text");
        label(
            dc,
            "Nobody Mod Manager",
            rect(s(53), 1, s(300), l.caption - 1),
            TEXT,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        if !caption_font.is_null() {
            SelectObject(dc, app.font);
            DeleteObject(caption_font);
        }
        frame(dc, rect(0, 0, l.w, l.h), 0x002f3844);
        fill(dc, rect(0, l.hero, l.w, l.body - l.hero), 0x00101316);
        // The v7 pane darkens gently from #211810 to #110f0e.
        let pane_h = (l.footer - l.body).max(1);
        for y in 0..pane_h {
            let red = 33 - 16 * y / pane_h;
            let green = 24 - 9 * y / pane_h;
            let blue = 16 - 2 * y / pane_h;
            fill(
                dc,
                rect(l.split, l.body + y, l.w - l.split, 1),
                (red | (green << 8) | (blue << 16)) as u32,
            );
        }
        fill(dc, rect(0, l.footer, l.w, l.h - l.footer), 0x00101418);
        fill(dc, rect(0, l.hero, l.w, 1), 0x003c5068);
        fill(dc, rect(0, l.body, l.w, 1), 0x00272e37);
        fill(dc, rect(l.split, l.body, 1, l.footer - l.body), 0x00272e37);
        fill(dc, rect(0, l.footer, l.w, 1), 0x002c394b);
        let old = SelectObject(dc, app.font);
        let title_size = s(89).min((l.hero - l.caption) * 32 / 100).max(s(25));
        let f = font(dc, title_size, true, "Bahnschrift SemiCondensed");
        fill(
            dc,
            rect(
                l.margin,
                l.hero - s(200).min((l.hero - l.caption) * 7 / 10),
                s(48),
                s(3).max(1),
            ),
            0x003d79d7,
        );
        let spacing = SetTextCharacterExtra(dc, -s(4));
        label(
            dc,
            "NOBODY",
            rect(
                l.margin + s(1),
                l.hero - s(199).min((l.hero - l.caption) * 70 / 100),
                s(520),
                title_size + s(12),
            ),
            TEXT,
            DT_LEFT | DT_SINGLELINE,
        );
        SetTextCharacterExtra(dc, spacing);
        if !f.is_null() {
            SelectObject(dc, app.font);
            DeleteObject(f);
        }
        let subsize = s(62).min((l.hero - l.caption) * 22 / 100).max(s(20));
        let f = font(dc, subsize, true, "Bahnschrift SemiCondensed");
        let spacing = SetTextCharacterExtra(dc, -s(1));
        label(
            dc,
            "MOD MANAGER",
            rect(
                l.margin + s(1),
                l.hero - s(106).min((l.hero - l.caption) * 37 / 100),
                s(500),
                subsize + s(12),
            ),
            AMBER,
            DT_LEFT | DT_SINGLELINE,
        );
        SetTextCharacterExtra(dc, spacing);
        if !f.is_null() {
            SelectObject(dc, app.font);
            DeleteObject(f);
        }
        let body_bold = font(dc, s(15), true, "Segoe UI Variable Text");
        label(
            dc,
            "Game executable",
            rect(
                l.margin,
                l.hero,
                l.path.left - l.margin - s(8),
                l.body - l.hero,
            ),
            MUTED,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        if !body_bold.is_null() {
            SelectObject(dc, app.font);
            DeleteObject(body_bold);
        }
        fill(dc, l.path, 0x000c0d0f);
        frame(dc, l.path, 0x00272e37);
        let f = font(dc, s(33), true, "Bahnschrift SemiCondensed");
        label(
            dc,
            "Mods",
            rect(l.margin, l.add.top - s(2), s(90), s(46)),
            TEXT,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        if !f.is_null() {
            SelectObject(dc, app.font);
            DeleteObject(f);
        }
        fill(dc, l.header, 0x00141a22);
        frame(dc, l.header, 0x00272e37);
        for (text, x) in [
            ("MOD", l.header.left + s(43)),
            ("VERSION", l.header.left + l.col1),
            ("STATE", l.header.left + l.col1 + l.col2),
        ] {
            label(
                dc,
                text,
                rect(
                    x,
                    l.header.top,
                    l.header.right - x,
                    l.header.bottom - l.header.top,
                ),
                MUTED,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );
        }
        let chosen = app
            .selected
            .as_deref()
            .and_then(|id| app.rows.iter().find(|r| r.id == id));
        let x = l.split + s(32);
        let right = l.w - l.margin;
        let width = (right - x).max(1);
        if let Some(row) = chosen {
            let detail = DetailLayout::new(&l, app.dpi);
            fill(
                dc,
                rect(x, detail.title_y, s(3).max(1), detail.title_h),
                AMBER,
            );
            let f = font(
                dc,
                s(42).min((l.footer - l.body) / 8).max(s(20)),
                true,
                "Bahnschrift SemiCondensed",
            );
            let spacing = SetTextCharacterExtra(dc, -s(2));
            label(
                dc,
                &row.name,
                rect(
                    x + s(17),
                    detail.title_y - s(10),
                    width - s(18),
                    detail.title_h + s(12),
                ),
                TEXT,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            SetTextCharacterExtra(dc, spacing);
            if !f.is_null() {
                SelectObject(dc, app.font);
                DeleteObject(f);
            }
            let iy = detail.image_y;
            let ih = detail.image_h;
            let ir = rect(x, iy, width, ih);
            fill(dc, ir, 0x00090b0d);
            if row
                .id
                .eq_ignore_ascii_case("com.nobody221126.nobodyorderautomation")
            {
                bitmap(
                    dc,
                    app.assets.ship,
                    rect(ir.left + 1, ir.top + 1, (width - 2).max(0), (ih - 2).max(0)),
                );
            }
            frame(dc, ir, 0x003b5167);
            let y = detail.description_y;
            let desc = if row
                .id
                .eq_ignore_ascii_case("com.nobody221126.nobodyorderautomation")
            {
                "Skip packing orders one by one."
            } else {
                "Mod details"
            };
            label(
                dc,
                desc,
                rect(x, y, width, s(22)),
                MUTED,
                DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            for (title, value, offset) in [
                (
                    "Plugin name",
                    row.plugin_name.as_deref().unwrap_or("Unknown"),
                    detail.label_offsets[0],
                ),
                ("Plugin GUID", row.id.as_str(), detail.label_offsets[1]),
            ] {
                let label_font = font(dc, s(14), true, "Segoe UI Variable Text");
                label(
                    dc,
                    title,
                    rect(x, y + offset, width, s(20)),
                    MUTED,
                    DT_LEFT | DT_SINGLELINE,
                );
                if !label_font.is_null() {
                    SelectObject(dc, app.font);
                    DeleteObject(label_font);
                }
                let field = rect(x, y + offset + detail.field_offset, width, detail.field_h);
                fill(dc, field, 0x000c0e10);
                frame(dc, field, 0x00272e37);
                let value_font = if title == "Plugin GUID" {
                    font(dc, s(13), false, "Consolas")
                } else {
                    null_mut()
                };
                label(
                    dc,
                    value,
                    rect(x + s(12), field.top, width - s(24), detail.field_h),
                    TEXT,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
                );
                if !value_font.is_null() {
                    SelectObject(dc, app.font);
                    DeleteObject(value_font);
                }
            }
        } else {
            label(
                dc,
                "No mod selected",
                rect(x, l.body + s(24), width, s(40)),
                MUTED,
                DT_LEFT | DT_SINGLELINE,
            );
        }
        let count = app
            .rows
            .iter()
            .filter(|r| r.available && app.settings.enabled.contains(&r.id))
            .count();
        let cy = l.footer + s(33);
        let diameter = s(19).max(1);
        let circle = rect(l.margin, cy - diameter / 2, diameter, diameter);
        let brush = CreateSolidBrush(AMBER);
        let previous_brush = SelectObject(dc, brush);
        let previous_pen = SelectObject(dc, GetStockObject(NULL_PEN));
        Ellipse(dc, circle.left, circle.top, circle.right, circle.bottom);
        SelectObject(dc, previous_pen);
        SelectObject(dc, previous_brush);
        DeleteObject(brush);
        let pen = CreatePen(PS_SOLID, s(2).max(1), 0x00071224);
        let previous_pen = SelectObject(dc, pen);
        MoveToEx(dc, circle.left + diameter * 25 / 100, cy, null_mut());
        LineTo(
            dc,
            circle.left + diameter * 43 / 100,
            cy + diameter * 18 / 100,
        );
        LineTo(
            dc,
            circle.left + diameter * 77 / 100,
            cy - diameter * 20 / 100,
        );
        SelectObject(dc, previous_pen);
        DeleteObject(pen);
        let count_x = l.margin + diameter + s(10);
        let divider_x = l.margin + s(165);
        let count_font = font(dc, s(15), true, "Segoe UI Variable Text");
        label(
            dc,
            &format!("{count} mods enabled"),
            rect(count_x, l.footer + s(18), divider_x - count_x - s(8), s(30)),
            TEXT,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        if !count_font.is_null() {
            SelectObject(dc, app.font);
            DeleteObject(count_font);
        }
        fill(dc, rect(divider_x, l.footer + s(23), 1, s(20)), 0x00313e50);
        label(
            dc,
            "Changes apply on next launch",
            rect(
                divider_x + s(24),
                l.footer + s(18),
                l.w - divider_x - s(170),
                s(30),
            ),
            MUTED,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        SelectObject(dc, old);
        EndPaint(app.hwnd, &ps);
    }
}
// Shared by drawing and hit-testing; coordinates are ListView client pixels.
pub fn checkbox_rect(row: RECT, dpi: i32) -> RECT {
    let s = |n: i32| n * dpi / 96;
    RECT {
        left: row.left + s(15),
        top: (row.top + row.bottom - s(19)) / 2,
        right: row.left + s(34),
        bottom: (row.top + row.bottom + s(19)) / 2,
    }
}

pub unsafe fn list_item(app: &App, item: &DRAWITEMSTRUCT) {
    unsafe {
        let Some(&idx) = app.visible.get(item.itemID as usize) else {
            return;
        };
        let row = &app.rows[idx];
        let mut r = item.rcItem;
        let dc = item.hDC;
        let mut viewport = RECT::default();
        // The list supplies the row's y coordinates. Paint its full visible width,
        // which may be wider than the sum of the native column widths.
        if GetClientRect(app.list, &mut viewport) != 0 {
            r.right = viewport.right;
        }
        let s = |n: i32| n * app.dpi / 96;
        let selected = app.selected.as_deref() == Some(row.id.as_str());
        let enabled = app.settings.enabled.contains(&row.id);
        let bg = if selected {
            0x00121c2b
        } else if item.itemID.is_multiple_of(2) {
            0x00101215
        } else {
            0x00111519
        };
        fill(dc, r, bg);
        fill(
            dc,
            RECT {
                left: r.left,
                top: r.bottom - 1,
                right: r.right,
                bottom: r.bottom,
            },
            0x00202731,
        );
        fill(
            dc,
            RECT {
                left: r.left,
                top: r.top,
                right: r.left + 1,
                bottom: r.bottom,
            },
            0x00272e37,
        );
        fill(
            dc,
            RECT {
                left: r.right - 1,
                top: r.top,
                right: r.right,
                bottom: r.bottom,
            },
            0x00272e37,
        );
        if selected {
            fill(
                dc,
                RECT {
                    left: r.left,
                    top: r.top,
                    right: r.left + s(3),
                    bottom: r.bottom,
                },
                AMBER,
            );
        }
        let c = checkbox_rect(r, app.dpi);
        fill(dc, c, if enabled { 0x00295ca0 } else { 0x000e1215 });
        frame(dc, c, if enabled { 0x005389bb } else { 0x005b7182 });
        if enabled {
            label(
                dc,
                "✓",
                c,
                0x00071224,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
        }
        let mut rr = r;
        rr.left += s(43);
        let old_font = GetCurrentObject(dc, OBJ_FONT as u32);
        let row_font = font(dc, s(17), true, "Segoe UI Variable Text");
        rr.right = r.left + Layout::new(app).col1;
        label(
            dc,
            &row.name,
            rr,
            TEXT,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        if !row_font.is_null() {
            SelectObject(dc, old_font);
            DeleteObject(row_font);
        }
        let l = Layout::new(app);
        rr.left = r.left + l.col1;
        rr.right = rr.left + l.col2;
        label(
            dc,
            &row.version,
            rr,
            MUTED,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        rr.left = rr.right;
        rr.right = r.right;
        let state_font = font(dc, s(15), true, "Segoe UI Variable Text");
        label(
            dc,
            &format!(
                "{}  {}",
                if enabled && row.available {
                    "●"
                } else {
                    "○"
                },
                row_state(enabled, row.available)
            ),
            rr,
            if enabled && row.available {
                AMBER
            } else {
                MUTED
            },
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        if !state_font.is_null() {
            SelectObject(dc, old_font);
            DeleteObject(state_font);
        }
        if item.itemState & ODS_FOCUS != 0
            && GetFocus() == app.list
            && SendMessageW(app.list, WM_QUERYUISTATE, 0, 0) as u32 & UISF_HIDEFOCUS == 0
        {
            let mut focus = r;
            focus.left += s(3);
            DrawFocusRect(dc, &focus);
        }
    }
}
fn shape_points(r: RECT) -> [POINT; 28] {
    let w = r.right - r.left;
    let h = r.bottom - r.top;
    let pt = |x: i32, y: i32| POINT {
        x: r.left + w * x / 100,
        y: r.top + h * y / 100,
    };
    // The polygon is the v7 CSS --edge-shape, shared by painting and hit testing.
    [
        pt(1, 7),
        pt(4, 5),
        pt(15, 2),
        pt(25, 5),
        pt(41, 2),
        pt(59, 4),
        pt(72, 1),
        pt(87, 4),
        pt(97, 2),
        pt(99, 13),
        pt(98, 25),
        pt(100, 54),
        pt(99, 71),
        pt(99, 91),
        pt(96, 98),
        pt(84, 96),
        pt(71, 99),
        pt(57, 97),
        pt(46, 100),
        pt(31, 96),
        pt(22, 100),
        pt(6, 97),
        pt(2, 94),
        pt(1, 80),
        pt(2, 58),
        pt(0, 48),
        pt(1, 25),
        pt(1, 7),
    ]
}
pub unsafe fn shape_window(hwnd: HWND) {
    unsafe {
        let mut rect: RECT = zeroed();
        GetClientRect(hwnd, &mut rect);
        let points = shape_points(rect);
        let region = CreatePolygonRgn(points.as_ptr(), points.len() as i32, ALTERNATE);
        if !region.is_null() && SetWindowRgn(hwnd, region, 1) == 0 {
            DeleteObject(region);
        }
    }
}
pub unsafe fn search_decoration(hwnd: HWND, dpi: i32, show_cue: bool) {
    unsafe {
        let dc = GetDC(hwnd);
        if dc.is_null() {
            return;
        }
        let mut r: RECT = zeroed();
        GetClientRect(hwnd, &mut r);
        let s = |n: i32| n * dpi / 96;
        let cy = (r.top + r.bottom) / 2;
        let old_pen = SelectObject(dc, CreatePen(PS_SOLID, s(1).max(1), MUTED));
        let pen = GetCurrentObject(dc, OBJ_PEN as u32);
        let old_brush = SelectObject(dc, GetStockObject(NULL_BRUSH));
        Ellipse(dc, s(10), cy - s(6), s(21), cy + s(5));
        MoveToEx(dc, s(19), cy + s(4), null_mut());
        LineTo(dc, s(23), cy + s(8));
        SelectObject(dc, old_brush);
        SelectObject(dc, old_pen);
        DeleteObject(pen);
        r.left += s(28);
        let font = SendMessageW(hwnd, WM_GETFONT, 0, 0) as *mut c_void;
        let old = if font.is_null() {
            null_mut()
        } else {
            SelectObject(dc, font)
        };
        if show_cue {
            label(
                dc,
                "Search mods",
                r,
                MUTED,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }
        if !old.is_null() {
            SelectObject(dc, old);
        }
        ReleaseDC(hwnd, dc);
    }
}
pub unsafe fn button(item: &DRAWITEMSTRUCT, dpi: i32) {
    unsafe {
        let dc = item.hDC;
        let r = item.rcItem;
        let pressed = item.itemState & ODS_SELECTED != 0;
        if matches!(item.CtlID as usize, ID_MINIMIZE | ID_MAXIMIZE | ID_CLOSE) {
            fill(dc, r, if pressed { 0x002d2823 } else { 0x00131518 });
            let face = font(dc, 18 * dpi / 96, false, "Segoe UI Variable Text");
            let text = match item.CtlID as usize {
                ID_MINIMIZE => "−",
                ID_MAXIMIZE => "□",
                _ => "×",
            };
            label(
                dc,
                text,
                r,
                0x00aebbc7,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            if !face.is_null() {
                SelectObject(dc, GetStockObject(SYSTEM_FONT));
                DeleteObject(face);
            }
            return;
        }
        let play = item.CtlID as usize == ID_PLAY;
        {
            fill(dc, r, BG);
            let w = r.right - r.left;
            let h = r.bottom - r.top;
            let points = shape_points(r);
            let region = CreatePolygonRgn(points.as_ptr(), points.len() as i32, ALTERNATE);
            let saved = SaveDC(dc);
            if !region.is_null() {
                SelectClipRgn(dc, region);
            }
            // Smooth horizontal color stops sampled from the v7 controls; no repeated grid texture.
            let stops: &[(i32, [i32; 3])] = if play {
                &[
                    (0, [120, 61, 27]),
                    (7, [148, 84, 37]),
                    (21, [174, 107, 52]),
                    (72, [159, 94, 46]),
                    (93, [136, 73, 32]),
                    (100, [75, 39, 20]),
                ]
            } else {
                &[
                    (0, [12, 9, 6]),
                    (7, [26, 19, 13]),
                    (19, [47, 34, 22]),
                    (85, [25, 18, 13]),
                    (100, [10, 8, 7]),
                ]
            };
            for x in 0..w.max(1) {
                let t = x * 100 / w.max(1);
                let pair = stops
                    .windows(2)
                    .find(|pair| t <= pair[1].0)
                    .unwrap_or(&stops[stops.len() - 2..]);
                let span = (pair[1].0 - pair[0].0).max(1);
                let mut rgb = [0u32; 3];
                for (index, channel) in rgb.iter_mut().enumerate() {
                    let value = pair[0].1[index]
                        + (pair[1].1[index] - pair[0].1[index]) * (t - pair[0].0) / span;
                    *channel = (value - if pressed { 14 } else { 0 }).clamp(0, 255) as u32;
                }
                fill(
                    dc,
                    RECT {
                        left: r.left + x,
                        top: r.top,
                        right: r.left + x + 1,
                        bottom: r.bottom,
                    },
                    rgb[0] | rgb[1] << 8 | rgb[2] << 16,
                );
            }
            if play {
                fill(
                    dc,
                    RECT {
                        left: r.left + w * 10 / 100,
                        top: r.bottom - 3 * dpi / 96,
                        right: r.left + w * 27 / 100,
                        bottom: r.bottom - dpi / 96,
                    },
                    0x003873bb,
                );
            }
            RestoreDC(dc, saved);
            if !region.is_null() {
                DeleteObject(region);
            }
            let outline = if item.itemState & ODS_FOCUS != 0 {
                0x0066abed
            } else if play {
                0x004e8dc9
            } else {
                0x00365f80
            };
            let pen = CreatePen(PS_SOLID, 1, outline);
            let old = SelectObject(dc, pen);
            Polyline(dc, points.as_ptr(), points.len() as i32);
            MoveToEx(
                dc,
                points[points.len() - 1].x,
                points[points.len() - 1].y,
                null_mut(),
            );
            LineTo(dc, points[0].x, points[0].y);
            SelectObject(dc, old);
            DeleteObject(pen);
            if play {
                let cx = r.left + w / 2 - w / 8;
                let cy = (r.top + r.bottom) / 2;
                let sz = (h / 7).max(3);
                let triangle = [
                    POINT {
                        x: cx - sz / 2,
                        y: cy - sz,
                    },
                    POINT {
                        x: cx - sz / 2,
                        y: cy + sz,
                    },
                    POINT { x: cx + sz, y: cy },
                ];
                let brush = CreateSolidBrush(TEXT);
                let previous = SelectObject(dc, brush);
                let previous_pen = SelectObject(dc, GetStockObject(NULL_PEN));
                Polygon(dc, triangle.as_ptr(), 3);
                SelectObject(dc, previous_pen);
                SelectObject(dc, previous);
                DeleteObject(brush);
            }
        }
        let mut buffer = [0u16; 256];
        GetWindowTextW(item.hwndItem, buffer.as_mut_ptr(), 255);
        let text =
            String::from_utf16_lossy(&buffer[..buffer.iter().position(|c| *c == 0).unwrap_or(255)]);
        let mut text_rect = r;
        if play {
            text_rect.left += (r.right - r.left) / 10;
        }
        let old_font = GetCurrentObject(dc, OBJ_FONT as u32);
        let control_font = SendMessageW(item.hwndItem, WM_GETFONT, 0, 0) as HGDIOBJ;
        if !control_font.is_null() {
            SelectObject(dc, control_font);
        }
        let button_font = if play {
            font(dc, 26 * dpi / 96, true, "Bahnschrift SemiCondensed")
        } else if item.CtlID as usize == ID_ADD || item.CtlID as usize == ID_BROWSE {
            font(dc, 16 * dpi / 96, true, "Segoe UI")
        } else {
            null_mut()
        };
        label(
            dc,
            &text,
            text_rect,
            if item.CtlID as usize == ID_ADD {
                AMBER
            } else {
                TEXT
            },
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        if !old_font.is_null() {
            SelectObject(dc, old_font);
        }
        if !button_font.is_null() {
            DeleteObject(button_font);
        }
        if item.itemState & ODS_FOCUS != 0
            && SendMessageW(item.hwndItem, WM_QUERYUISTATE, 0, 0) as u32 & UISF_HIDEFOCUS == 0
        {
            let mut inset = r;
            inset.left += 4;
            inset.top += 4;
            inset.right -= 4;
            inset.bottom -= 4;
            DrawFocusRect(dc, &inset);
        }
    }
}
pub unsafe fn control_color(dc: HDC, path: bool) -> isize {
    unsafe {
        let background = if path { 0x000c0d0f } else { PANEL };
        SetTextColor(dc, TEXT);
        SetBkColor(dc, background);
        SetDCBrushColor(dc, background);
        GetStockObject(DC_BRUSH) as isize
    }
}
