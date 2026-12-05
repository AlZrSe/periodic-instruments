#![allow(clippy::missing_safety_doc)]
// Minimal Win32 embedded editor for VST3 host windows.
// This avoids winit/iced event-loop crashes inside DAW processes.

use crate::elements::factory::get_element_category;
use crate::elements::registry::ElementRegistry;
use crate::ui::periodic_table::layout::PeriodicTableLayout;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

type HWND = isize;
type HINSTANCE = isize;
type HDC = isize;
type HBRUSH = isize;
type WPARAM = usize;
type LPARAM = isize;
type LRESULT = isize;
type ATOM = u16;
type UINT = u32;
type DWORD = u32;
type BOOL = i32;

const WS_CHILD: u32 = 0x4000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_CLIPCHILDREN: u32 = 0x0200_0000;
const WM_DESTROY: u32 = 0x0002;
const WM_PAINT: u32 = 0x000F;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_SIZE: u32 = 0x0005;
const DT_SINGLELINE: u32 = 0x20;
const DT_CENTER: u32 = 0x01;
const DT_VCENTER: u32 = 0x04;
const DT_LEFT: u32 = 0x0000;
const TRANSPARENT: i32 = 1;
const GWLP_USERDATA: i32 = -21;
const COLOR_WINDOW: u32 = 5;

#[repr(C)]
#[derive(Copy, Clone)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
struct POINT {
    x: i32,
    y: i32,
}
#[repr(C)]
struct PAINTSTRUCT {
    hdc: HDC,
    f_erase: BOOL,
    rc_paint: RECT,
    f_restore: BOOL,
    f_inc_update: BOOL,
    rgb_reserved: [u8; 32],
}
#[repr(C)]
struct WNDCLASSEXW {
    cb_size: UINT,
    style: UINT,
    lpfn_wnd_proc: unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HINSTANCE,
    h_icon: isize,
    h_cursor: isize,
    hbr_background: HBRUSH,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: isize,
}
#[repr(C)]
#[derive(Copy, Clone)]
struct MSG {
    hwnd: HWND,
    message: UINT,
    w_param: WPARAM,
    l_param: LPARAM,
    time: DWORD,
    pt: POINT,
    l_private: DWORD,
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(wc: *const WNDCLASSEXW) -> ATOM;
    fn CreateWindowExW(
        ex_style: DWORD,
        class_name: *const u16,
        window_name: *const u16,
        style: DWORD,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: HWND,
        menu: isize,
        inst: HINSTANCE,
        param: *mut std::ffi::c_void,
    ) -> HWND;
    fn DefWindowProcW(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
    fn ShowWindow(hwnd: HWND, cmd: i32) -> BOOL;
    fn DestroyWindow(hwnd: HWND) -> BOOL;
    fn BeginPaint(hwnd: HWND, ps: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(hwnd: HWND, ps: *const PAINTSTRUCT) -> BOOL;
    fn FillRect(hdc: HDC, rc: *const RECT, brush: HBRUSH) -> i32;
    fn InvalidateRect(hwnd: HWND, rc: *const RECT, erase: BOOL) -> BOOL;
    fn GetClientRect(hwnd: HWND, rc: *mut RECT) -> BOOL;
    fn SetWindowLongPtrW(hwnd: HWND, index: i32, new_long: isize) -> isize;
    fn GetWindowLongPtrW(hwnd: HWND, index: i32) -> isize;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    fn SetTextColor(hdc: HDC, color: u32) -> u32;
    fn DrawTextW(hdc: HDC, text: *const u16, len: i32, rc: *mut RECT, format: UINT) -> i32;
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    fn LoadCursorW(inst: HINSTANCE, name: usize) -> isize;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: u32) -> HBRUSH;
    fn DeleteObject(obj: isize) -> BOOL;
}

fn to_wide(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

fn category_color(z: u8) -> u32 {
    match get_element_category(z) {
        crate::elements::factory::ElementCategory::AlkaliMetal => rgb(244, 98, 98),
        crate::elements::factory::ElementCategory::AlkalineEarthMetal => rgb(255, 180, 80),
        crate::elements::factory::ElementCategory::TransitionMetal => rgb(90, 170, 255),
        crate::elements::factory::ElementCategory::PostTransitionMetal => rgb(120, 200, 170),
        crate::elements::factory::ElementCategory::Metalloid => rgb(180, 140, 255),
        crate::elements::factory::ElementCategory::Nonmetal => rgb(120, 220, 120),
        crate::elements::factory::ElementCategory::Halogen => rgb(255, 160, 80),
        crate::elements::factory::ElementCategory::NobleGas => rgb(255, 140, 220),
        crate::elements::factory::ElementCategory::Lanthanide => rgb(255, 210, 90),
        crate::elements::factory::ElementCategory::Actinide => rgb(255, 120, 140),
    }
}

struct EditorState {
    selected: u8,
}

static mut CLASS_REGISTERED: bool = false;
static CLASS_NAME: &str = "PeriodicInstrumentsEditorWin32";

pub struct Win32EditorWindow {
    hwnd: HWND,
}

impl Win32EditorWindow {
    pub fn create(parent: HWND, width: i32, height: i32) -> Result<Self, String> {
        unsafe {
            let hinst = GetModuleHandleW(null());
            let class_name = to_wide(CLASS_NAME);
            if !CLASS_REGISTERED {
                let wc = WNDCLASSEXW {
                    cb_size: size_of::<WNDCLASSEXW>() as UINT,
                    style: 0,
                    lpfn_wnd_proc: wnd_proc,
                    cb_cls_extra: 0,
                    cb_wnd_extra: 0,
                    h_instance: hinst,
                    h_icon: 0,
                    h_cursor: LoadCursorW(0, 32512 /* IDC_ARROW */),
                    hbr_background: (COLOR_WINDOW as isize + 1) as HBRUSH,
                    lpsz_menu_name: null(),
                    lpsz_class_name: class_name.as_ptr(),
                    h_icon_sm: 0,
                };
                if RegisterClassExW(&wc) == 0 {
                    // may already exist; continue
                }
                CLASS_REGISTERED = true;
            }

            let state = Box::new(EditorState { selected: 1 });
            let state_ptr = Box::into_raw(state) as *mut std::ffi::c_void;
            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                to_wide("Periodic Instruments").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN,
                0,
                0,
                width.max(200),
                height.max(200),
                parent,
                0,
                hinst,
                state_ptr,
            );
            if hwnd == 0 {
                drop(Box::from_raw(state_ptr as *mut EditorState));
                return Err("CreateWindowExW failed".to_string());
            }
            // Fallback in case WM_NCCREATE didn't store it (should already be set there).
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
            ShowWindow(hwnd, 1);
            InvalidateRect(hwnd, null(), 1);
            Ok(Self { hwnd })
        }
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    pub fn destroy(&self) {
        unsafe {
            if self.hwnd != 0 {
                DestroyWindow(self.hwnd);
            }
        }
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        0x0001 /* WM_CREATE */ => {
            // lparam points to CREATESTRUCTW; lpCreateParams is at offset of last field.
            // Simpler: we passed param and will set in WM_NCCREATE/CREATESTRUCT handling below.
            // But we can also read from CREATESTRUCTW.
            let cs = lparam as *const isize;
            if !cs.is_null() {
                // CREATESTRUCTW.lpCreateParams is the last field (offset depends on arch).
                // On x64 it's at offset 9 * 8? easier compute via known layout: after 10 pointer/ints.
                // Instead, handle WM_NCCREATE style: Windows passes same lparam.
            }
            0
        }
        0x0081 /* WM_NCCREATE */ => {
            // CREATESTRUCTW.lpCreateParams is the first field (offset 0) on both x86/x64.
            let cs = lparam as *const isize;
            if !cs.is_null() {
                let create_params = *cs; // lpCreateParams
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, create_params);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_SIZE => {
            InvalidateRect(hwnd, null(), 1);
            0
        }
        WM_ERASEBKGND => 1,
        WM_LBUTTONDOWN => {
            let x = (lparam as i32) & 0xFFFF;
            let y = ((lparam as i32) >> 16) & 0xFFFF;
            let y = if y > 0x7FFF { y - 0x10000 } else { y }; // sign extend
            let mut rc: RECT = zeroed();
            GetClientRect(hwnd, &mut rc);
            let w = (rc.right - rc.left).max(1);
            let h = (rc.bottom - rc.top).max(1);
            let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut EditorState;
            if !state_ptr.is_null() {
                if let Some(z) = hit_test(x, y, w, h) {
                    (*state_ptr).selected = z;
                    InvalidateRect(hwnd, null(), 0);
                }
            }
            0
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc: RECT = zeroed();
            GetClientRect(hwnd, &mut rc);
            paint(hdc, rc, hwnd);
            EndPaint(hwnd, &ps);
            0
        }
        WM_DESTROY => {
            let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut EditorState;
            if !state_ptr.is_null() {
                drop(Box::from_raw(state_ptr));
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn hit_test(x: i32, y: i32, w: i32, h: i32) -> Option<u8> {
    let layout = layout_metrics(w, h);
    // main table
    for z in 1u8..=94 {
        let pos = PeriodicTableLayout::calculate_position(z);
        if pos.is_fblock {
            continue;
        }
        let col = (pos.group - 1) as i32;
        let row = (pos.period - 1) as i32;
        let rect = cell_rect(layout.left, layout.top, layout.cell, col, row);
        if contains(rect, x, y) {
            return Some(z);
        }
    }
    // f-block
    for z in 1u8..=94 {
        let pos = PeriodicTableLayout::calculate_position(z);
        if !pos.is_fblock {
            continue;
        }
        let row = pos.fblock_row.unwrap_or(0) as i32;
        let col = pos.fblock_col.unwrap_or(0) as i32;
        let rect = cell_rect(
            layout.left + 2 * layout.cell,
            layout.fblock_top,
            layout.cell,
            col,
            row,
        );
        if contains(rect, x, y) {
            return Some(z);
        }
    }
    None
}

fn contains(r: RECT, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

#[derive(Clone, Copy)]
struct LayoutMetrics {
    left: i32,
    top: i32,
    cell: i32,
    fblock_top: i32,
}

fn layout_metrics(w: i32, _h: i32) -> LayoutMetrics {
    let left = 10;
    let top = 54;
    let usable_w = (w - left - 10).max(180);
    let cell = (usable_w / 18).clamp(28, 64);
    let fblock_top = top + 7 * cell + 20;
    LayoutMetrics {
        left,
        top,
        cell,
        fblock_top,
    }
}

fn cell_rect(left: i32, top: i32, cell: i32, col: i32, row: i32) -> RECT {
    let pad = 2;
    RECT {
        left: left + col * cell + pad,
        top: top + row * cell + pad,
        right: left + (col + 1) * cell - pad,
        bottom: top + (row + 1) * cell - pad,
    }
}

unsafe fn paint(hdc: HDC, rc: RECT, hwnd: HWND) {
    // background
    let bg = CreateSolidBrush(rgb(18, 18, 22));
    FillRect(hdc, &rc, bg);
    DeleteObject(bg);

    SetBkMode(hdc, TRANSPARENT);

    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut EditorState;
    let selected = if state_ptr.is_null() {
        1
    } else {
        (*state_ptr).selected
    };

    let w = rc.right - rc.left;
    let h = rc.bottom - rc.top;
    let layout = layout_metrics(w, h);

    // header
    let title = to_wide("Periodic Instruments");
    let mut title_rc = RECT {
        left: 10,
        top: 8,
        right: w - 10,
        bottom: 30,
    };
    SetTextColor(hdc, rgb(240, 240, 240));
    DrawTextW(
        hdc,
        title.as_ptr(),
        -1,
        &mut title_rc,
        DT_LEFT | DT_SINGLELINE | DT_VCENTER,
    );

    let sel_name = ElementRegistry::get(selected)
        .map(|s| format!("Selected: {} ({})  Z={}", s.name, s.symbol, s.atomic_number))
        .unwrap_or_else(|| format!("Selected: Z={}", selected));
    let sel = to_wide(&sel_name);
    let mut sel_rc = RECT {
        left: 10,
        top: 30,
        right: w - 10,
        bottom: 50,
    };
    SetTextColor(hdc, rgb(200, 200, 210));
    DrawTextW(
        hdc,
        sel.as_ptr(),
        -1,
        &mut sel_rc,
        DT_LEFT | DT_SINGLELINE | DT_VCENTER,
    );

    // main table
    for z in 1u8..=94 {
        let pos = PeriodicTableLayout::calculate_position(z);
        if pos.is_fblock {
            continue;
        }
        let col = (pos.group - 1) as i32;
        let row = (pos.period - 1) as i32;
        let rect = cell_rect(layout.left, layout.top, layout.cell, col, row);
        draw_cell(hdc, rect, z, z == selected);
    }

    // f-block labels
    let lan = to_wide("Lanthanides");
    let mut lan_rc = RECT {
        left: layout.left,
        top: layout.fblock_top,
        right: layout.left + 2 * layout.cell - 4,
        bottom: layout.fblock_top + layout.cell,
    };
    SetTextColor(hdc, rgb(180, 180, 190));
    DrawTextW(
        hdc,
        lan.as_ptr(),
        -1,
        &mut lan_rc,
        DT_LEFT | DT_SINGLELINE | DT_VCENTER,
    );
    let act = to_wide("Actinides");
    let mut act_rc = RECT {
        left: layout.left,
        top: layout.fblock_top + layout.cell,
        right: layout.left + 2 * layout.cell - 4,
        bottom: layout.fblock_top + 2 * layout.cell,
    };
    DrawTextW(
        hdc,
        act.as_ptr(),
        -1,
        &mut act_rc,
        DT_LEFT | DT_SINGLELINE | DT_VCENTER,
    );

    for z in 1u8..=94 {
        let pos = PeriodicTableLayout::calculate_position(z);
        if !pos.is_fblock {
            continue;
        }
        let row = pos.fblock_row.unwrap_or(0) as i32;
        let col = pos.fblock_col.unwrap_or(0) as i32;
        let rect = cell_rect(
            layout.left + 2 * layout.cell,
            layout.fblock_top,
            layout.cell,
            col,
            row,
        );
        draw_cell(hdc, rect, z, z == selected);
    }

    // footer
    let footer = to_wide("Click an element to select it. (Embedded Win32 editor fallback)");
    let mut footer_rc = RECT {
        left: 10,
        top: h - 28,
        right: w - 10,
        bottom: h - 6,
    };
    SetTextColor(hdc, rgb(150, 150, 160));
    DrawTextW(
        hdc,
        footer.as_ptr(),
        -1,
        &mut footer_rc,
        DT_LEFT | DT_SINGLELINE | DT_VCENTER,
    );
}

unsafe fn draw_cell(hdc: HDC, rect: RECT, z: u8, selected: bool) {
    let color = category_color(z);
    let fill = if selected { rgb(255, 255, 255) } else { color };
    let brush = CreateSolidBrush(fill);
    FillRect(hdc, &rect, brush);
    DeleteObject(brush);

    // border for selected
    if selected {
        let border = CreateSolidBrush(rgb(30, 30, 30));
        // simple border by drawing smaller inner rect
        let inner = RECT {
            left: rect.left + 2,
            top: rect.top + 2,
            right: rect.right - 2,
            bottom: rect.bottom - 2,
        };
        let inner_brush = CreateSolidBrush(color);
        FillRect(hdc, &inner, inner_brush);
        DeleteObject(inner_brush);
        DeleteObject(border);
    }

    if let Some(spec) = ElementRegistry::get(z) {
        let mut sym_rc = rect;
        SetTextColor(
            hdc,
            if selected {
                rgb(10, 10, 10)
            } else {
                rgb(15, 15, 18)
            },
        );
        let sym = to_wide(spec.symbol);
        DrawTextW(
            hdc,
            sym.as_ptr(),
            -1,
            &mut sym_rc,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );

        // atomic number small at top-left
        let mut num_rc = RECT {
            left: rect.left + 3,
            top: rect.top + 1,
            right: rect.right - 2,
            bottom: rect.top + 14,
        };
        let num = to_wide(&z.to_string());
        SetTextColor(
            hdc,
            if selected {
                rgb(20, 20, 20)
            } else {
                rgb(25, 25, 30)
            },
        );
        DrawTextW(hdc, num.as_ptr(), -1, &mut num_rc, DT_LEFT | DT_SINGLELINE);
    }
}
