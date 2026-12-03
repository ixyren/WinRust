//! topbar: bars on every secondary monitor (#124) with full UpdateLayeredWindow antialiased rendering,
//! smooth VSync reveal/hide animations, macOS magnification wave, hover fades, and full click support.
use super::*;
use windows_sys::Win32::Graphics::Gdi::{EnumDisplayMonitors, HMONITOR};

struct SecBar {
    hwnd: HWND,
    mon: [i32; 4], // monitor (left, top, right, bottom)
    dib_dc: HDC,
    dib_bmp: HBITMAP,
    dib_bits: *mut u32,
    dib_w: i32,
    dib_h: i32,
    bg_dc: HDC,
    bg_bmp: HBITMAP,
    bg_key: u64,
    bar_p: f32,
    bar_last: Option<Instant>,
    anim_active: bool,
    want_show: bool,
    desk_t: u64,
    desk_hide: bool,
    hot: i32,
    mouse_pos: Option<f32>,
    mag_pos: f32,
    mag_strength: f32,
    mag_last: Option<Instant>,
    hv: HashMap<i32, (f32, u64)>,
    press: (i32, u64),
    busy: bool,
}

impl SecBar {
    fn new(hwnd: HWND, mon: [i32; 4]) -> Self {
        Self {
            hwnd,
            mon,
            dib_dc: null_mut(),
            dib_bmp: null_mut(),
            dib_bits: null_mut(),
            dib_w: 0,
            dib_h: 0,
            bg_dc: null_mut(),
            bg_bmp: null_mut(),
            bg_key: 0,
            bar_p: 1.0,
            bar_last: None,
            anim_active: false,
            want_show: true,
            desk_t: 0,
            desk_hide: false,
            hot: NONE,
            mouse_pos: None,
            mag_pos: 0.0,
            mag_strength: 0.0,
            mag_last: None,
            hv: HashMap::new(),
            press: (i32::MIN, 0),
            busy: false,
        }
    }

    unsafe fn free_gdi(&mut self) {
        if !self.dib_bmp.is_null() {
            DeleteObject(self.dib_bmp);
            self.dib_bmp = null_mut();
        }
        if !self.dib_dc.is_null() {
            DeleteDC(self.dib_dc);
            self.dib_dc = null_mut();
        }
        self.dib_bits = null_mut();
        self.dib_w = 0;
        self.dib_h = 0;
        if !self.bg_bmp.is_null() {
            DeleteObject(self.bg_bmp);
            self.bg_bmp = null_mut();
        }
        if !self.bg_dc.is_null() {
            DeleteDC(self.bg_dc);
            self.bg_dc = null_mut();
        }
        self.bg_key = 0;
    }
}

thread_local! {
    static BARS: RefCell<Vec<SecBar>> = const { RefCell::new(Vec::new()) };
}

fn off_marker() -> PathBuf {
    appdata_file("topbar-primary-only.txt")
}

pub(crate) fn enabled() -> bool {
    !off_marker().exists()
}

pub(crate) fn set_enabled(on: bool) {
    let _ = if on { std::fs::remove_file(off_marker()) } else { std::fs::write(off_marker(), "1") };
    if !on {
        for &t in unsafe { tray() }.iter().skip(1) {
            unsafe { ShowWindow(t, SW_SHOWNA) }; // our bars go: explorer's own come back on those monitors
        }
    }
}

fn bar_handles() -> Vec<(HWND, [i32; 4])> {
    BARS.with_borrow(|b| b.iter().map(|s| (s.hwnd, s.mon)).collect())
}

fn rect([left, top, right, bottom]: [i32; 4]) -> RECT {
    RECT { left, top, right, bottom }
}

/// Every monitor but the primary one.
unsafe fn others() -> Vec<[i32; 4]> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, lp: LPARAM) -> i32 {
        let mut mi: MONITORINFO = zeroed();
        mi.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(m, &mut mi) != 0 && mi.dwFlags & 1 == 0 {
            let r = mi.rcMonitor;
            (*(lp as *mut Vec<[i32; 4]>)).push([r.left, r.top, r.right, r.bottom]);
        }
        1
    }
    let mut v: Vec<[i32; 4]> = Vec::new();
    EnumDisplayMonitors(null_mut(), null(), Some(each), &mut v as *mut _ as LPARAM);
    v
}

fn height() -> i32 {
    if vert() { sc(BAR_H) } else { bar_h() }
}

/// The bar's full-edge rectangle on a monitor.
#[cfg(test)]
fn bar_rect(m: [i32; 4], h: i32, top: bool) -> [i32; 4] {
    if top { [m[0], m[1], m[2], m[1] + h] } else { [m[0], m[3] - h, m[2], m[3]] }
}

/// What stays for maximized windows when the bar takes `strip` pixels.
fn work(m: [i32; 4], strip: i32, top: bool) -> [i32; 4] {
    if top { [m[0], m[1] + strip, m[2], m[3]] } else { [m[0], m[1], m[2], m[3] - strip] }
}

fn sec_gap() -> i32 {
    if vert() { 0 } else { dock_gap() }
}

/// Pure geometry calculation for a secondary monitor bar given layout parameters (unit-testable without touching disk).
fn sec_bar_rect_for(m: [i32; 4], btns_len: usize, compact: bool, floating: bool, align: u8, top: bool, h: i32, gap: i32) -> [i32; 4] {
    let mw = (m[2] - m[0]).max(1);
    let y0 = if top { m[1] + gap } else { m[3] - h - gap };
    if compact || floating {
        let b_gap = sc(4);
        let max_bw = max_btn_w();
        let cw = clock_w();
        let compact_w = sc(14) + btns_len.max(1) as i32 * (max_bw + b_gap) + cw + sc(10);
        let edge_pad = gap.max(sc(8)).min((mw - sc(120)).max(0) / 2);
        let max_w = (mw - 2 * edge_pad).max(sc(220).min(mw));
        let min_w = sc(220).min(mw);
        let w = if compact {
            compact_w.clamp(min_w, max_w)
        } else {
            (mw * 3 / 5).max(sc(560).min(max_w)).clamp(min_w, max_w)
        };
        let x0 = match align {
            1 => m[0] + edge_pad,
            2 => m[2] - w - edge_pad,
            _ => m[0] + (mw - w) / 2,
        };
        [x0, y0, x0 + w, y0 + h]
    } else {
        [m[0], y0, m[2], y0 + h]
    }
}

/// Target visible screen rectangle `[left, top, right, bottom]` of a secondary monitor bar,
/// respecting full-width, floating-width, and compact content-fit dock shapes + alignment.
fn sec_bar_rect(m: [i32; 4], btns_len: usize) -> [i32; 4] {
    sec_bar_rect_for(
        m,
        btns_len,
        is_compact_fit(),
        dock(),
        i18n::style::bar_align(),
        at_top(),
        height(),
        sec_gap(),
    )
}

fn sec_slide_offset(bar_p: f32) -> i32 {
    let d = ((1.0 - bar_p) * (height() + sec_gap()) as f32) as i32;
    if at_top() { -d } else { d }
}

/// Creates, moves or removes the secondary monitor bars to match monitors and settings.
pub(crate) unsafe fn sync() {
    let want = if enabled() { others() } else { Vec::new() };
    let existing_mons: Vec<[i32; 4]> = BARS.with_borrow(|b| b.iter().map(|s| s.mon).collect());
    if existing_mons != want {
        release();
        let hi = GetModuleHandleW(null());
        let class = wide("topbar_second");
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: hi,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: class.as_ptr(),
            ..zeroed()
        });
        let now = now_ms();
        let made = want
            .iter()
            .map(|&m| {
                let w = CreateWindowExW(
                    WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_LAYERED,
                    class.as_ptr(),
                    null(),
                    WS_POPUP,
                    m[0],
                    m[1],
                    1,
                    1,
                    null_mut(),
                    null_mut(),
                    hi,
                    null(),
                );
                let mut sb = SecBar::new(w, m);
                sb.desk_t = now;
                sb
            })
            .collect();
        BARS.set(made);
    }
    let btns_len = BTNS.with_borrow(|b| b.len());
    for (w, m) in bar_handles() {
        let b = sec_bar_rect(m, btns_len);
        let slide = BARS.with_borrow(|bars| bars.iter().find(|s| s.hwnd == w).map_or(0, |s| sec_slide_offset(s.bar_p)));
        let strip = if dock() || i18n::style::autohide() { 0 } else { height() + sec_gap() };
        SetWindowPos(w, HWND_TOPMOST, b[0], b[1] + slide, (b[2] - b[0]).max(1), (b[3] - b[1]).max(1), SWP_NOACTIVATE | SWP_NOZORDER);
        set_work_area(rect(work(m, strip, at_top())));
        present_sec(w);
    }
    update(BAR.load(Relaxed) as HWND);
}

/// Keeps secondary bars sized for compact-fit mode when app button count changes.
pub(crate) unsafe fn sync_sizes() {
    if !is_compact_fit() {
        return;
    }
    let btns_len = BTNS.with_borrow(|b| b.len());
    for (w, m) in bar_handles() {
        let b = sec_bar_rect(m, btns_len);
        let (bw, bh) = ((b[2] - b[0]).max(1), (b[3] - b[1]).max(1));
        let mut wr: RECT = zeroed();
        if GetWindowRect(w, &mut wr) != 0 && (wr.right - wr.left != bw || wr.bottom - wr.top != bh || wr.left != b[0]) {
            let slide = BARS.with_borrow(|bars| bars.iter().find(|s| s.hwnd == w).map_or(0, |s| sec_slide_offset(s.bar_p)));
            SetWindowPos(w, null_mut(), b[0], b[1] + slide, bw, bh, SWP_NOACTIVATE | SWP_NOZORDER);
            present_sec(w);
        }
    }
}

/// Whether a non-maximized foreground window on monitor `m` overlaps this secondary floating dock.
unsafe fn sec_dock_covered(m: [i32; 4], b: [i32; 4]) -> bool {
    if !dock() {
        return false;
    }
    let fg = GetForegroundWindow();
    if fg.is_null() || IsIconic(fg) != 0 || IsZoomed(fg) != 0 || fg == BAR.load(Relaxed) as HWND || fly::any_open() {
        return false;
    }
    if BARS.with_borrow(|bars| bars.iter().any(|s| s.hwnd == fg)) {
        return false;
    }
    let mut r: RECT = zeroed();
    if GetWindowRect(fg, &mut r) == 0 {
        return false;
    }
    r.right > m[0] && r.left < m[2] && r.bottom > b[1] && r.top < b[3] && r.right > b[0] && r.left < b[2]
}

/// Hidden under a fullscreen window of its monitor, and with auto-hide while the pointer is away.
pub(crate) unsafe fn update(main: HWND) {
    let list = bar_handles();
    if list.is_empty() {
        return;
    }
    let covered = fg_covers(main).map(|m| [m.left, m.top, m.right, m.bottom]);
    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt);
    let now = now_ms();
    let delay = i18n::style::hide_delay_ms() as u64;
    let ah = i18n::style::autohide();
    let trig = sc(6).max(4);
    let stay_pad = sc(10);
    let btns_len = BTNS.with_borrow(|b| b.len());
    let mut animate = Vec::new();
    BARS.with_borrow_mut(|bars| {
        for s in bars.iter_mut() {
            let m = s.mon;
            let b = sec_bar_rect(m, btns_len);
            let vis = s.bar_p > 0.05;
            let in_x = pt.x >= m[0] && pt.x < m[2];
            let over = in_x
                && if at_top() {
                    if vis { pt.y >= m[1] && pt.y < b[3] + stay_pad } else { pt.y >= m[1] && pt.y < m[1] + trig }
                } else if vis {
                    pt.y >= b[1] - stay_pad && pt.y < m[3]
                } else {
                    pt.y >= m[3] - trig && pt.y < m[3]
                };
            let is_cov = covered == Some(m);
            let dock_cov = sec_dock_covered(m, b);
            let dynamic_hide = ah || dock_cov;
            let popup_open = fly::any_open();
            if is_cov || !dynamic_hide || popup_open || over {
                s.desk_t = now;
            }
            s.desk_hide = !is_cov && dynamic_hide && now.saturating_sub(s.desk_t) >= delay;
            let want = !is_cov && !s.desk_hide;
            let need_init = want && IsWindowVisible(s.hwnd) == 0 && !s.anim_active;
            if s.want_show != want || need_init {
                s.want_show = want;
                s.bar_last = Some(Instant::now());
                s.anim_active = true;
                animate.push(s.hwnd);
            }
        }
    });
    for w in animate {
        sec_step(w);
    }
}

pub(crate) unsafe fn redraw_all() {
    for (w, _) in bar_handles() {
        present_sec(w);
    }
}

pub(crate) unsafe fn invalidate() {
    redraw_all();
}

/// Removes the bars and gives their strips back.
pub(crate) unsafe fn release() {
    let mut old = BARS.take();
    for s in old.iter_mut() {
        s.free_gdi();
        DestroyWindow(s.hwnd);
    }
    restore_work_areas();
}

/// Also for `--restore`: a killed bar's strips are still reserved.
pub(crate) unsafe fn restore_work_areas() {
    for m in others() {
        set_work_area(rect(m));
    }
}

/// (left of the first button, button width) for `n` buttons on a bar `w` wide with `side` kept free at both ends.
#[cfg(test)]
fn row(w: i32, n: i32, gap: i32, max: i32, side: i32, left: bool) -> (i32, i32) {
    let n = n.max(1);
    let room = w - 2 * side;
    let bw = ((room + gap) / n - gap).clamp(max / 3, max);
    let used = n * (bw + gap) - gap;
    (if left { gap } else { ((w - used) / 2).max(gap) }, bw)
}

fn clock_w() -> i32 {
    sc(96)
}

unsafe fn geometry(width: i32) -> (i32, i32, i32) {
    let n = BTNS.with_borrow(|b| b.len()) as i32;
    let gap = sc(4);
    let max_bw = max_btn_w();
    let sl = i18n::style::start_left();
    let cw = clock_w();
    let margin = if is_compact_fit() { cw + sc(10) } else { cw + sc(12) };
    let room = (width - margin - sc(12)).max(sc(20));
    let group_n = (n - i32::from(sl)).max(1);
    let start_slot = if sl { max_bw + gap } else { 0 };
    let bw = ((room - start_slot + gap) / group_n - gap).clamp(max_bw / 3, max_bw);
    let left_min = sc(6) + if sl { bw + gap } else { 0 };
    let used = group_n * (bw + gap) - gap;
    let right_limit = (width - cw - sc(8) - used).max(left_min);
    let x0 = if is_compact_fit() {
        left_min
    } else {
        match i18n::style::buttons_align() {
            1 => left_min,
            2 => left_min + ((right_limit - left_min) / 2).max(0),
            3 => right_limit,
            _ => ((width - used) / 2).max(left_min).min(right_limit),
        }
    };
    (x0, bw, n)
}

fn btn_x_pos(i: i32, x0: i32, bw: i32, gap: i32, sl: bool) -> i32 {
    if i == 0 && sl {
        sc(6)
    } else {
        x0 + (i - i32::from(sl)) * (bw + gap)
    }
}

/// CLOCK, a button index (0 = Start) or NONE.
unsafe fn hit(w: HWND, x: i32) -> i32 {
    let mut r: RECT = zeroed();
    GetClientRect(w, &mut r);
    if x >= r.right - clock_w() {
        return CLOCK;
    }
    let (x0, bw, n) = geometry(r.right);
    let gap = sc(4);
    let sl = i18n::style::start_left();
    if sl && x >= sc(6) && x < sc(6) + bw {
        return 0;
    }
    let (d, step) = (x - x0, bw + gap);
    let idx = if d < 0 || d % step >= bw { -1 } else { d / step + i32::from(sl) };
    if idx < i32::from(sl) || idx >= n { NONE } else { idx }
}

unsafe fn ensure_sec_dib(s: &mut SecBar, wdc: HDC, w: i32, h: i32) -> bool {
    if !s.dib_dc.is_null() && s.dib_w == w && s.dib_h == h && !s.dib_bits.is_null() {
        return true;
    }
    if s.dib_dc.is_null() {
        s.dib_dc = CreateCompatibleDC(wdc);
    }
    if !s.dib_bmp.is_null() {
        DeleteObject(s.dib_bmp);
        s.dib_bmp = null_mut();
    }
    let mut bi: BITMAPINFO = zeroed();
    bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bi.bmiHeader.biWidth = w;
    bi.bmiHeader.biHeight = -h;
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    bi.bmiHeader.biCompression = BI_RGB;
    let mut raw: *mut core::ffi::c_void = null_mut();
    s.dib_bmp = CreateDIBSection(s.dib_dc, &bi, DIB_RGB_COLORS, &mut raw, null_mut(), 0);
    s.dib_bits = raw as *mut u32;
    if s.dib_bmp.is_null() || s.dib_bits.is_null() {
        return false;
    }
    SelectObject(s.dib_dc, s.dib_bmp);
    s.dib_w = w;
    s.dib_h = h;
    true
}

unsafe fn sec_bg_layer(s: &mut SecBar, cr: RECT) -> HDC {
    let p = pal();
    let key = key_of((
        cr.right,
        cr.bottom,
        at_top(),
        style().light(),
        format!("{:?}/{:?}/{}", style(), i18n::style::bar_shape(), i18n::style::corner_radius()),
        [p.bg, p.text, p.line, p.accent],
        SCALE.get().to_bits(),
    ));
    if s.bg_key == key && !s.bg_dc.is_null() {
        return s.bg_dc;
    }
    if s.bg_dc.is_null() {
        s.bg_dc = CreateCompatibleDC(s.dib_dc);
    }
    if !s.bg_bmp.is_null() {
        DeleteObject(s.bg_bmp);
    }
    s.bg_bmp = CreateCompatibleBitmap(s.dib_dc, cr.right, cr.bottom);
    SelectObject(s.bg_dc, s.bg_bmp);
    s.bg_key = key;
    let lit = mix(pal().bg, pal().text, if is_macos() || is_floating() { 0.06 } else { 0.045 });
    for y in 0..cr.bottom {
        fill(s.bg_dc, RECT { left: 0, top: y, right: cr.right, bottom: y + 1 }, mix(lit, pal().bg, (y as f32 / sc(18) as f32).min(1.0)), 0);
    }
    winrust_common::style::backdrop(s.bg_dc, cr, sc(100) as f32 / 100.0);
    s.bg_dc
}

unsafe fn sec_hv(hv_map: &mut HashMap<i32, (f32, u64)>, busy: &mut bool, key: i32, on: bool, now: u64) -> f32 {
    let target = if on { 1.0 } else { 0.0 };
    let v = {
        let e = hv_map.entry(key).or_insert((0.0, now));
        let dt = now.saturating_sub(e.1).min(50) as f32;
        e.1 = now;
        e.0 = if e.0 < target { (e.0 + dt / 130.0).min(target) } else { (e.0 - dt / 180.0).max(target) };
        e.0
    };
    if v != target {
        *busy = true;
    }
    ease(v)
}

unsafe fn sec_press_t(press: (i32, u64), busy: &mut bool, key: i32, now: u64) -> f32 {
    let (k, t0) = press;
    let t = now.saturating_sub(t0) as f32 / 320.0;
    if k != key || t >= 1.0 {
        return 0.0;
    }
    *busy = true;
    (1.0 - t) * (1.0 - t)
}

fn step_sec_mag(s: &mut SecBar) {
    if i18n::style::hover_anim() != 2 {
        s.mag_strength = 0.0;
        s.mag_last = None;
        return;
    }
    let now = Instant::now();
    let dt = s.mag_last.replace(now).map_or(0.016f32, |prev| now.saturating_duration_since(prev).as_secs_f32().min(0.05));
    let target_st = if s.mouse_pos.is_some() { 1.0f32 } else { 0.0f32 };
    let spd = if target_st > s.mag_strength { 26.0f32 } else { 18.0f32 };
    let mut next_st = s.mag_strength + (target_st - s.mag_strength) * (1.0 - (-dt * spd).exp());
    if (target_st - next_st).abs() < 0.005 {
        next_st = target_st;
    }
    let prev_st = s.mag_strength;
    s.mag_strength = next_st;
    if let Some(mp) = s.mouse_pos {
        let cur = if prev_st <= 0.01 { mp } else { s.mag_pos };
        let next_pos = cur + (mp - cur) * (1.0 - (-dt * 34.0).exp());
        s.mag_pos = if (mp - next_pos).abs() < 0.25 { mp } else { next_pos };
        if (mp - s.mag_pos).abs() > 0.25 {
            s.busy = true;
        }
    }
    if (next_st - target_st).abs() > 0.005 {
        s.busy = true;
    } else if next_st == 0.0 {
        s.mag_last = None;
    }
}

unsafe fn present_sec(hwnd: HWND) {
    if hwnd.is_null() || IsWindow(hwnd) == 0 {
        return;
    }
    let mut cr: RECT = zeroed();
    GetClientRect(hwnd, &mut cr);
    let (w, h) = (cr.right, cr.bottom);
    if w <= 0 || h <= 0 {
        return;
    }

    let now = now_ms();
    let [f_txt, f_small, _, f_bold] = bar_fonts();
    let (x0, bw, _) = geometry(w);
    let gap = sc(4);
    let sl = i18n::style::start_left();
    let cw = clock_w();
    let brad = btn_radius();
    let hov_mode = i18n::style::hover_anim();
    let mag_s = i18n::style::mag_scale();
    let mag_sp = i18n::style::mag_spread();
    let scale = SCALE.get();
    let fg = GetForegroundWindow();
    let btns_len = BTNS.with_borrow(|b| b.len());

    let wdc = GetDC(null_mut());
    let prepared: Option<(HDC, *mut u32, [i32; 4], f32, bool)> = BARS.with_borrow_mut(|bars| {
        let Some(s) = bars.iter_mut().find(|s| s.hwnd == hwnd) else {
            return None;
        };
        if !ensure_sec_dib(s, wdc, w, h) {
            return None;
        }
        s.busy = false;
        step_sec_mag(s);
        let dc = s.dib_dc;
        let bg = sec_bg_layer(s, cr);
        BitBlt(dc, 0, 0, w, h, bg, 0, 0, SRCCOPY);
        SetBkMode(dc, TRANSPARENT as i32);
        let of = SelectObject(dc, f_txt);

        let (top, bot) = (sc(4), h - sc(4));
        let mid = (top + bot) / 2;
        let active_bg = mix(pal().active, pal().accent, 0.12);
        let mut icons: Vec<IconDraw> = Vec::new();
        let (hot, mag_pos, mag_st, press) = (s.hot, s.mag_pos, s.mag_strength, s.press);
        let mut busy = s.busy;

        BTNS.with_borrow(|btns| {
            for (i, b) in btns.iter().enumerate() {
                let x = btn_x_pos(i as i32, x0, bw, gap, sl);
                let r = RECT { left: x, top, right: x + bw, bottom: bot };
                let cx_f = x as f32 + bw as f32 * 0.5;
                let act = b.wins.contains(&fg);
                let att = !act && FLASH.with_borrow(|f| b.wins.iter().any(|w| f.contains(w)));
                let th = sec_hv(&mut s.hv, &mut busy, i as i32, hot == i as i32, now);
                let ta = sec_hv(&mut s.hv, &mut busy, 2000 + i as i32, act, now);
                let tp = sec_press_t(press, &mut busy, i as i32, now);
                if th > 0.01 || ta > 0.01 || tp > 0.0 {
                    fill(dc, r, mix(mix(mix(pal().bg, pal().hover, th), active_bg, ta), pal().accent, 0.5 * tp), brad);
                }
                if att {
                    fill(dc, r, mix(pal().bg, pal().accent, 0.4), brad);
                }
                let (m, dy, dpos) = if hov_mode == 2 {
                    mag_eval(cx_f, mag_pos, mag_st, bw, mag_s, mag_sp, scale)
                } else if hov_mode == 1 {
                    (1.0 + 0.06 * th, -((sc(1) as f32 * th) as i32), 0.0)
                } else {
                    (1.0, 0, 0.0)
                };
                if i == 0 {
                    let z = if hov_mode == 0 { 1.0 } else if hov_mode == 2 { m } else { 1.0 + 0.12 * th };
                    let squeeze = if i18n::style::open_anim() { 1.0 - 0.2 * tp } else { 1.0 };
                    let t = ((icon_sc(8) as f32) * z * squeeze) as i32;
                    let (g, cx) = (sc(1).max(1), (r.left + r.right) / 2 + dpos.round() as i32);
                    let tint = [mix(pal().accent, pal().text, 0.35), mix(pal().accent, pal().text, 0.15), mix(pal().accent, pal().text, 0.15), pal().accent];
                    for (k, (dx0, dy0)) in [(-1, -1), (0, -1), (-1, 0), (0, 0)].into_iter().enumerate() {
                        let (px, py) = (cx + if dx0 < 0 { -t - g } else { g }, mid + dy + if dy0 < 0 { -t - g } else { g });
                        fill(dc, RECT { left: px, top: py, right: px + t, bottom: py + t }, tint[k], sc(3));
                    }
                    continue;
                }
                let ic = match b.pin {
                    Some(p) => PINS.with_borrow(|pins| pins.get(p).map_or(null_mut(), |p| p.icon)),
                    None => b.icon,
                };
                let ic = if ic.is_null() { b.wins.first().map_or(ic, |&w| icon_of(w)) } else { ic };
                let squeeze = if i18n::style::open_anim() { 1.0 - 0.18 * tp } else { 1.0 };
                let isz = (icon_px() as f32 * m * squeeze).min((h - sc(2)) as f32).min((bw + sc(6)) as f32).max(sc(12) as f32);
                let cy_f = ((mid - sc(2) + dy) as f32).max(isz * 0.5 + sc(1) as f32);
                if !ic.is_null() {
                    icons.push(IconDraw { icon: ic, cx: cx_f + dpos, cy: cy_f, size: isz });
                }
                if !b.wins.is_empty() {
                    let min = b.wins.iter().all(|&w| IsIconic(w) != 0);
                    let col = if act || att { pal().accent } else if min { mix(pal().dim, pal().bg, 0.45) } else { pal().dim };
                    if is_macos() {
                        let ds = sc(4).max(3);
                        let py = bot - ds;
                        fill(dc, RECT { left: x + (bw - ds) / 2, top: py, right: x + (bw + ds) / 2, bottom: py + ds }, col, ds);
                        if b.wins.len() > 1 {
                            let gx = x + (bw + ds) / 2 + sc(3);
                            fill(dc, RECT { left: gx, top: py, right: gx + ds, bottom: py + ds }, col, ds);
                        }
                    } else {
                        let pw = sc(6) + (sc(12) as f32 * ta) as i32;
                        let py = bot - sc(4);
                        fill(dc, RECT { left: x + (bw - pw) / 2, top: py, right: x + (bw + pw) / 2, bottom: py + sc(3) }, col, sc(3));
                        if b.wins.len() > 1 {
                            fill(dc, RECT { left: x + (bw + pw) / 2 + sc(2), top: py, right: x + (bw + pw) / 2 + sc(5), bottom: py + sc(3) }, col, sc(3));
                        }
                    }
                }
            }
        });

        let cb = RECT { left: w - cw, top, right: w - sc(6), bottom: bot };
        let tc = sec_hv(&mut s.hv, &mut busy, CLOCK, hot == CLOCK || fly::is_open(fly::Kind::Cal), now);
        let pc = sec_press_t(press, &mut busy, CLOCK, now);
        if tc > 0.01 || pc > 0.0 {
            fill(dc, cb, mix(mix(pal().bg, pal().hover, tc), pal().accent, 0.5 * pc), brad);
        }
        let (tm, dt) = clock_texts();
        SelectObject(dc, f_bold);
        text(dc, &tm, RECT { bottom: mid + sc(1), ..cb }, pal().text, DT_CENTER);
        SelectObject(dc, f_small);
        text(dc, &dt, RECT { top: mid - sc(1), ..cb }, mix(pal().dim, pal().text, 0.35), DT_CENTER);
        SelectObject(dc, of);

        GdiFlush();
        let pixels = std::slice::from_raw_parts_mut(s.dib_bits, (w * h) as usize);
        draw_icons_smooth(pixels, w, h, &icons);
        let rad = bar_radius(h) as f32;
        let bw_px = i18n::style::border_width() as f32 * scale.max(1.0);
        let sheen = mix(pal().bg, pal().text, if is_macos() || is_floating() { 0.35 } else { 0.14 });
        apply_rounded_alpha(pixels, w, h, rad, bw_px, pal().line, sheen, !at_top() && !vert());

        s.busy = busy;
        Some((s.dib_dc, s.dib_bits, sec_bar_rect(s.mon, btns_len), s.bar_p, s.busy || s.anim_active))
    });
    ReleaseDC(null_mut(), wdc);

    if let Some((dc, _, b, bar_p, need_frame)) = prepared {
        let alpha = if bar_p >= 1.0 {
            (255 * i18n::style::bar_opacity() as u32 / 100) as u8
        } else {
            ((255.0 * i18n::style::bar_opacity() as f32 / 100.0) * (0.18 + 0.82 * bar_p)).clamp(0.0, 255.0) as u8
        };
        let pt_dst = POINT { x: b[0], y: b[1] + sec_slide_offset(bar_p) };
        let sz = SIZE { cx: w, cy: h };
        let pt_src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: alpha, AlphaFormat: AC_SRC_ALPHA as u8 };
        UpdateLayeredWindow(hwnd, null_mut(), &pt_dst, &sz, dc, &pt_src, 0, &blend, ULW_ALPHA);
        if need_frame {
            vsync_request_fly(hwnd);
        }
    }
}

/// Advances hide/reveal slide & alpha fade for one secondary monitor bar.
unsafe fn sec_step(hwnd: HWND) {
    let mut show_now = false;
    let mut hide_now = false;
    let mut still_running = false;
    BARS.with_borrow_mut(|bars| {
        let Some(s) = bars.iter_mut().find(|s| s.hwnd == hwnd) else {
            return;
        };
        let target = if s.want_show { 1.0f32 } else { 0.0f32 };
        let now = Instant::now();
        let dt = s.bar_last.replace(now).map_or(0.016f32, |prev| now.saturating_duration_since(prev).as_secs_f32().min(0.05));
        let mut next = if !i18n::style::bar_anim_on() {
            target
        } else {
            let speed = if s.want_show { 24.0f32 } else { 22.0f32 };
            let p = s.bar_p + (target - s.bar_p) * (1.0 - (-dt * speed).exp());
            if (target - p).abs() < 0.005 { target } else { p }
        };
        next = next.clamp(0.0, 1.0);
        s.bar_p = next;
        show_now = next > 0.0 && IsWindowVisible(hwnd) == 0;
        if (next - target).abs() < 0.001 {
            s.anim_active = false;
            s.bar_last = None;
            hide_now = next == 0.0;
        } else {
            s.anim_active = true;
            still_running = true;
        }
    });
    if show_now {
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
    present_sec(hwnd);
    if hide_now {
        ShowWindow(hwnd, SW_HIDE);
    } else if still_running {
        vsync_request_fly(hwnd);
    }
}

/// Start and the calendar open next to this bar instead of the primary one.
unsafe fn panel(hwnd: HWND, kind: fly::Kind) {
    fly::toggle_click(kind);
    let mut b: RECT = zeroed();
    GetWindowRect(hwnd, &mut b);
    fly::move_to_bar(kind, b, at_top());
}

unsafe fn press_button(hwnd: HWND, i: i32, msg: u32) {
    let mut b: RECT = zeroed();
    GetWindowRect(hwnd, &mut b);
    let mut pt: POINT = zeroed();
    GetCursorPos(&mut pt);
    match i {
        CLOCK if msg == WM_LBUTTONDOWN => panel(hwnd, fly::Kind::Cal),
        0 if msg == WM_LBUTTONDOWN => panel(hwnd, fly::Kind::Start),
        0 if msg == WM_RBUTTONDOWN => {
            start_menu();
            fly::move_menu_to_bar(b, pt.x, at_top());
        }
        1.. => {
            let wins = BTNS.with_borrow(|b| b.get(i as usize).map(|b| b.wins.clone())).unwrap_or_default();
            let at = wins.iter().position(|&w| w == GetForegroundWindow());
            match msg {
                WM_LBUTTONDOWN if wins.len() > 1 => {
                    let w = wins[at.map_or(0, |a| (a + 1) % wins.len())];
                    bring(w);
                }
                WM_LBUTTONDOWN => click(i, true, false),
                WM_RBUTTONDOWN => {
                    app_menu(BAR.load(Relaxed) as HWND, i);
                    fly::move_menu_to_bar(b, pt.x, at_top());
                }
                WM_MBUTTONDOWN => click(i, false, true),
                _ => {}
            }
        }
        NONE if msg == WM_RBUTTONDOWN => {
            fly::context_menu(pt.x);
            fly::move_menu_to_bar(b, pt.x, at_top());
        }
        _ => {}
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let x = (lp & 0xffff) as i16 as i32;
    match msg {
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as isize,
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            BeginPaint(hwnd, &mut ps);
            EndPaint(hwnd, &mut ps);
            present_sec(hwnd);
        }
        WM_VSYNC_FLY => {
            let anim = BARS.with_borrow(|bars| bars.iter().find(|s| s.hwnd == hwnd).is_some_and(|s| s.anim_active));
            if anim {
                sec_step(hwnd);
            } else {
                present_sec(hwnd);
            }
        }
        WM_MOUSEMOVE => {
            let mut tme = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
            TrackMouseEvent(&mut tme);
            let h = hit(hwnd, x);
            BARS.with_borrow_mut(|bars| {
                if let Some(s) = bars.iter_mut().find(|s| s.hwnd == hwnd) {
                    s.mouse_pos = Some(x as f32);
                    s.hot = h;
                }
            });
            present_sec(hwnd);
        }
        WM_MOUSELEAVE => {
            BARS.with_borrow_mut(|bars| {
                if let Some(s) = bars.iter_mut().find(|s| s.hwnd == hwnd) {
                    s.mouse_pos = None;
                    s.hot = NONE;
                }
            });
            present_sec(hwnd);
        }
        WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN => {
            let h = hit(hwnd, x);
            let now = now_ms();
            BARS.with_borrow_mut(|bars| {
                if let Some(s) = bars.iter_mut().find(|s| s.hwnd == hwnd) {
                    if h != NONE {
                        s.press = (h, now);
                    }
                }
            });
            press_button(hwnd, h, msg);
            present_sec(hwnd);
        }
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_at_the_monitors_edge() {
        let m = [1920, -200, 3840, 880]; // right of the primary, higher up
        assert_eq!(bar_rect(m, 40, false), [1920, 840, 3840, 880]);
        assert_eq!(bar_rect(m, 40, true), [1920, -200, 3840, -160]);
        assert_eq!(work(m, 40, false), [1920, -200, 3840, 840]);
        assert_eq!(work(m, 0, true), m); // auto-hide reserves nothing
    }

    #[test]
    fn buttons_centered_and_shrinking() {
        assert_eq!(row(1000, 3, 4, 44, 96, false), (430, 44));
        assert_eq!(row(1000, 3, 4, 44, 96, true), (4, 44));
        let (x0, bw) = row(1000, 40, 4, 44, 96, false);
        assert!(bw < 44 && x0 >= 96 && x0 + 40 * (bw + 4) <= 1000 - 96 + 4);
    }

    #[test]
    fn sec_bar_rect_honors_monitor_origin_and_compact_fit() {
        let m = [2560, 100, 4160, 1000]; // 1600x900 second monitor
        let r = sec_bar_rect_for(m, 5, true, true, 0, false, 40, 8);
        assert!(r[0] > m[0] && r[2] < m[2], "compact bar must sit centered inside second monitor: {r:?}");
        assert!(r[2] - r[0] < 1600);
        assert!(r[3] <= m[3]);
    }
}
