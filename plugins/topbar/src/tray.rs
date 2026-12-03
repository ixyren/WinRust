//! topbar: tray (split out of main.rs; shares its items through `super::*`).
use super::*;

/// First top-level window of the class that is not our own tray host (explorer's real taskbar).
pub(crate) unsafe fn find_other(class: &str) -> HWND {
    let (c, mut h) = (wide(class), null_mut());
    loop {
        h = FindWindowExW(null_mut(), h, c.as_ptr(), null());
        if h.is_null() || h != HOST.get() {
            return h;
        }
    }
}

/// Explorer's taskbars: the primary first (may be null), then one per other monitor. All of them: a second monitor's taskbar
/// left visible made every tick re-hide the others, which explorer then showed again (5 Hz flicker, #252).
pub(crate) unsafe fn tray() -> Vec<HWND> {
    let (c, mut h, mut v) = (wide("Shell_SecondaryTrayWnd"), null_mut(), vec![find_other("Shell_TrayWnd")]);
    loop {
        h = FindWindowExW(null_mut(), h, c.as_ptr(), null());
        if h.is_null() {
            return v;
        }
        if h != HOST.get() {
            v.push(h);
        }
    }
}

/// Tells every app to re-register its tray icon with whichever Shell_TrayWnd is found first.
pub(crate) unsafe fn announce() {
    PostMessageW(HWND_BROADCAST, RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()), 0, 0);
}

pub(crate) fn hide_onedrive() -> bool {
    // topbar.cfg sits next to the exe (the launcher writes it); no file or no line = OneDrive hidden
    std::env::current_exe().ok().and_then(|e| std::fs::read_to_string(e.with_file_name("topbar.cfg")).ok()).is_none_or(|c| !c.contains("hide_onedrive=0"))
}

/// Explorer's volume, network and power icons ({7820AE73/74/75-23E3-4229-82C1-E41CB67D5B9C}): the bar draws those itself.
/// Its other icons (printer queue, Safely Remove Hardware, microphone in use) stay (#127).
fn own_icon(guid: &[u8; 16]) -> bool {
    matches!(guid[0], 0x73..=0x75) && guid[1..] == [0xAE, 0x20, 0x78, 0xE3, 0x23, 0x29, 0x42, 0x82, 0xC1, 0xE4, 0x1C, 0xB6, 0x7D, 0x5B, 0x9C]
}

fn find_tray_slot(items: &[(usize, u32, [u8; 16])], h: usize, uid: u32, guid: [u8; 16], has_guid: bool) -> Option<usize> {
    if has_guid && guid != [0; 16] {
        if let Some(i) = items.iter().position(|(_, _, g)| *g == guid) {
            return Some(i);
        }
        return items.iter().position(|(eh, eu, g)| *eh == h && *eu == uid && *g == [0; 16]);
    }
    items.iter().position(|(eh, eu, _)| *eh == h && *eu == uid)
}

/// Removes tray entries whose callback window no longer exists so closed/crashed apps never leave dead icons behind.
pub(crate) unsafe fn prune_dead_tray() {
    TAPPS.with_borrow_mut(|t| {
        let mut i = 0;
        while i < t.len() {
            if !t[i].hwnd.is_null() && IsWindow(t[i].hwnd) == 0 {
                let dead = t.remove(i);
                if !dead.icon.is_null() {
                    crate::evict_icon_cache(dead.icon);
                    DestroyIcon(dead.icon);
                }
            } else {
                i += 1;
            }
        }
    });
}

/// WM_COPYDATA (dwData 1) from Shell_NotifyIcon: u32 magic, u32 NIM_*, then the platform-neutral NOTIFYICONDATA
/// (32-bit handles): hWnd@12 uID@16 uFlags@20 callback@24 hIcon@28 dwState@288 mask@292 version@808 guid@944.
pub(crate) unsafe fn tray_msg(d: &[u8]) {
    if d.len() < 960 {
        return;
    }
    let u = |o: usize| u32::from_le_bytes(d[o..o + 4].try_into().unwrap());
    let (op, flags, uid) = (u(4), u(20), u(16));
    let h = u(12) as i32 as isize as HWND;
    let guid: [u8; 16] = d[944..960].try_into().unwrap();
    let has_guid = flags & 0x20 != 0 || (op == 4 && guid != [0; 16]);
    let guid = if has_guid { guid } else { [0; 16] };
    TAPPS.with_borrow_mut(|t| {
        let keys: Vec<(usize, u32, [u8; 16])> = t.iter().map(|x| (x.hwnd as usize, x.uid, x.guid)).collect();
        let pos = find_tray_slot(&keys, h as usize, uid, guid, has_guid);
        match (op, pos) {
            (2, Some(i)) => {
                let removed = t.remove(i);
                if !removed.icon.is_null() {
                    crate::evict_icon_cache(removed.icon);
                    DestroyIcon(removed.icon);
                }
            }
            (4, Some(i)) => t[i].ver = u(808),
            (0 | 1, _) => {
                let i = match pos {
                    Some(i) => i,
                    None if op == 1 => return, // modify of an icon we never saw
                    None => {
                        if IsWindow(h) == 0 {
                            return;
                        }
                        let exe = exe_of(h);
                        let n = exe.rsplit('\\').next().unwrap_or("");
                        if (n == "explorer.exe" && own_icon(&guid)) || n == "topbar.exe" || (n == "onedrive.exe" && hide_onedrive()) {
                            return; // the system's own icons are drawn by the bar itself
                        }
                        t.push(TIcon { hwnd: h, uid, guid, icon: null_mut(), cb: 0, ver: 0, hidden: false, tip: String::new(), key: n.to_string() });
                        t.len() - 1
                    }
                };
                let x = &mut t[i];
                if has_guid && guid != [0; 16] {
                    x.guid = guid;
                }
                if flags & 1 != 0 {
                    x.cb = u(24);
                }
                if flags & 2 != 0 {
                    let ic = CopyIcon(u(28) as i32 as isize as HICON);
                    if !ic.is_null() {
                        if !x.icon.is_null() {
                            crate::evict_icon_cache(x.icon);
                            DestroyIcon(x.icon);
                        }
                        x.icon = ic;
                    }
                }
                if flags & 4 != 0 {
                    let w: Vec<u16> = d[32..288].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&c| c != 0).collect();
                    x.tip = String::from_utf16_lossy(&w);
                }
                if flags & 8 != 0 && u(292) & 1 != 0 {
                    x.hidden = u(288) & 1 != 0; // NIS_HIDDEN
                }
            }
            _ => {}
        }
    });
}

/// What ITaskbarList asks of the task band, applied to `skip`: DeleteTab (HSHELL_WINDOWDESTROYED for a window that lives
/// on) takes the window's button away, AddTab (HSHELL_WINDOWCREATED) gives it back. Closed windows are forgotten.
/// true = the window's button comes or goes.
fn taskband(skip: &mut Vec<HWND>, code: WPARAM, w: HWND, alive: impl Fn(HWND) -> bool) -> bool {
    skip.retain(|&x| alive(x));
    let had = skip.contains(&w);
    match code {
        2 if !had && alive(w) => skip.push(w),
        1 if had => skip.retain(|&x| x != w),
        _ => return false,
    }
    true
}

/// Parses `Shell_NotifyIconGetRect` (`WM_COPYDATA` `dwData == 3`) payload variants.
fn parse_tray_rect_query(d: &[u8]) -> Option<(u32, usize, u32, [u8; 16], bool)> {
    let u = |o: usize| u32::from_le_bytes(d[o..o + 4].try_into().unwrap());
    for off in [0usize, 4, 8] {
        if d.len() >= off + 4 && matches!(u(off), 1 | 2) {
            let h = if d.len() >= off + 12 { u(off + 8) as i32 as isize as usize } else { 0 };
            let uid = if d.len() >= off + 16 { u(off + 12) } else { 0 };
            let guid: [u8; 16] = if d.len() >= off + 32 { d[off + 16..off + 32].try_into().unwrap() } else { [0; 16] };
            return Some((u(off), h, uid, guid, guid != [0; 16]));
        }
    }
    None
}

pub(crate) unsafe extern "system" fn tray_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg != 0 && msg == SH_MSG.get() {
        // ITaskbarList on the task band we named in TaskbandHWND. Tauri's skipTaskbar works this way, and Tauri sends it again
        // when the bar announces itself (TaskbarCreated), so a restarted bar learns it too.
        if SKIP.with_borrow_mut(|s| taskband(s, wp, lp as HWND, |x| IsWindow(x) != 0)) {
            let bar = BAR.load(Relaxed) as HWND;
            if !bar.is_null() && !WIN_DIRTY.replace(true) {
                SetTimer(bar, 8, 30, None);
            }
        }
        return 0;
    }
    if msg == WM_COPYDATA {
        let c = &*(lp as *const Cds);
        if c.dw == 1 && c.cb >= 960 {
            tray_msg(std::slice::from_raw_parts(c.p, c.cb as usize));
            let fly = TRAYFLY.get();
            if !fly.is_null() && IsWindowVisible(fly) != 0 && over_idx().is_empty() && !TRAY_DRAG_ACTIVE.get() {
                ShowWindow(fly, SW_HIDE);
            }
            let bar = BAR.load(Relaxed) as HWND;
            if !bar.is_null() {
                sync_bar_size(bar);
                invalidate_bar(bar);
            }
            return 1;
        }
        if c.dw == 3 {
            let d = if !c.p.is_null() { std::slice::from_raw_parts(c.p, c.cb as usize) } else { &[] };
            let (query, h, uid, guid, has_guid) = parse_tray_rect_query(d).unwrap_or((1, 0, 0, [0; 16], false));
            let rc = tray_item_rect(h as HWND, uid, guid, has_guid);
            let (px, py) = if query == 2 { (rc.right, rc.bottom) } else { (rc.left, rc.top) };
            return ((px as u16 as usize) | ((py as u16 as usize) << 16)) as LRESULT;
        }
        // SHAppBarMessage (our own bar's work-area reservation, ABM_SETSTATE...) also goes to "Shell_TrayWnd": hand it to explorer's
        // with a timeout: a hung explorer must not freeze the bar
        let mut r = 0usize;
        SendMessageTimeoutW(find_other("Shell_TrayWnd"), msg, wp, lp, SMTO_ABORTIFHUNG, 2000, &mut r);
        return r as LRESULT;
    }
    DefWindowProcW(hwnd, msg, wp, lp)
}

thread_local! {
    static LAST_CLICK: Cell<(usize, u32, u32)> = const { Cell::new((0, 0, 0)) }; // (icon window, icon id, tick) of the last left click
    static LAST_TRAY_POS: Cell<(i32, i32, u64)> = const { Cell::new((0, 0, 0)) }; // screen position and timestamp of last tray interaction
}

/// Recent screen coordinates where a tray icon was clicked (valid for 5 s).
pub(crate) unsafe fn last_tray_pos() -> Option<(i32, i32)> {
    let (x, y, t) = LAST_TRAY_POS.get();
    (t != 0 && now_ms().saturating_sub(t) <= 5000).then_some((x, y))
}

/// Posts the same messages explorer would for a click on the icon; the app shows its own window or menu.
pub(crate) unsafe fn tray_click(t: (HWND, u32, u32, u32), left: bool) {
    let (hwnd, uid, cb, ver) = t;
    if cb == 0 || hwnd.is_null() || IsWindow(hwnd) == 0 {
        return;
    }
    AllowSetForegroundWindow(u32::MAX); // helper/companion processes (Electron, tray daemons) may open the menu
    let mut pt: POINT = zeroed();
    GetCursorPos(&mut pt);
    LAST_TRAY_POS.set((pt.x, pt.y, now_ms()));
    let xy = ((pt.x as u16 as u32) | ((pt.y as u16 as u32) << 16)) as usize;
    let post = |ev: u32| {
        if ver >= 4 {
            PostMessageW(hwnd, cb, xy, (ev | (uid & 0xffff) << 16) as isize);
        } else {
            PostMessageW(hwnd, cb, uid as usize, ev as isize);
        }
    };
    // what Explorer sends: the raw button messages always, plus NIN_SELECT / WM_CONTEXTMENU for version 4. Many apps open
    // only on the button-up or the double click (Steam), so NIN_SELECT alone left them dead (#115).
    let now = windows_sys::Win32::System::SystemInformation::GetTickCount();
    let prev = if left { LAST_CLICK.replace((hwnd as usize, uid, now)) } else { (0, 0, 0) };
    let double = left && (prev.0, prev.1) == (hwnd as usize, uid) && now.wrapping_sub(prev.2) <= GetDoubleClickTime();
    if double {
        LAST_CLICK.set((0, 0, 0)); // a third click starts a new pair
    }
    match (left, ver >= 4) {
        (true, v4) => {
            [WM_LBUTTONDOWN, WM_LBUTTONUP].into_iter().for_each(post);
            if v4 { post(0x400); } // NIN_SELECT
            if double { post(WM_LBUTTONDBLCLK); }
        }
        (false, v4) => {
            [WM_RBUTTONDOWN, WM_RBUTTONUP].into_iter().for_each(post);
            if v4 { post(WM_CONTEXTMENU); }
        }
    }
}

thread_local! {
    pub(crate) static TRAY_DRAG_ACTIVE: Cell<bool> = const { Cell::new(false) };
}

fn bar_idx_from(entries: &[(&str, bool)], shown: &[String]) -> Vec<usize> {
    let mut out = Vec::new();
    for key in shown {
        for (i, &(k, hidden)) in entries.iter().enumerate() {
            if !hidden && k == key && !out.contains(&i) {
                out.push(i);
            }
        }
    }
    out
}

/// Indices into TAPPS of the icons kept on the bar, preserving user drag order in SHOWN.
pub(crate) fn bar_idx() -> Vec<usize> {
    let shown = SHOWN.with_borrow(|s| s.clone()).unwrap_or_default();
    if shown.is_empty() {
        return Vec::new();
    }
    TAPPS.with_borrow(|t| {
        let entries: Vec<(&str, bool)> = t.iter().map(|x| (x.key.as_str(), x.hidden)).collect();
        bar_idx_from(&entries, &shown)
    })
}

/// Whether the overflow chevron should be visible on the bar (hidden automatically when there are no hidden icons).
pub(crate) fn has_chevron() -> bool {
    !over_idx().is_empty() || TRAY_DRAG_ACTIVE.get()
}

/// Bar slots of the tray: optional overflow chevron plus the icons kept on the bar.
pub(crate) fn tray_count() -> usize {
    bar_idx().len() + usize::from(has_chevron())
}

/// Indices into TAPPS of the icons only the flyout shows (everything not kept on the bar).
pub(crate) fn over_idx() -> Vec<usize> {
    let bar = bar_idx();
    TAPPS.with_borrow(|t| (0..t.len()).filter(|i| !t[*i].hidden && !bar.contains(i)).collect())
}

fn write_shown(cur: Vec<String>) {
    let _ = std::fs::write(appdata_file("topbar-tray.txt"), cur.join("\n"));
    SHOWN.set(Some(cur));
    unsafe {
        let bar = BAR.load(Relaxed) as HWND;
        sync_bar_size(bar);
        if !bar.is_null() {
            invalidate_bar(bar);
        }
    }
}

pub(crate) fn set_shown(key: &str, show: bool) {
    let mut cur = SHOWN.with_borrow(|s| s.clone()).unwrap_or_default();
    if show {
        if !cur.iter().any(|k| k == key) {
            cur.push(key.to_string());
            write_shown(cur);
        }
    } else if let Some(p) = cur.iter().position(|k| k == key) {
        cur.remove(p);
        write_shown(cur);
    }
}

pub(crate) fn reorder_shown(from: &str, to: &str) -> bool {
    if from == to {
        return false;
    }
    let mut cur = SHOWN.with_borrow(|s| s.clone()).unwrap_or_default();
    let (Some(a), Some(b)) = (cur.iter().position(|k| k == from), cur.iter().position(|k| k == to)) else {
        return false;
    };
    let item = cur.remove(a);
    cur.insert(b, item);
    write_shown(cur);
    true
}

pub(crate) fn toggle_shown(key: &str) {
    let shown_now = SHOWN.with_borrow(|s| s.as_ref().is_some_and(|v| v.iter().any(|k| k == key)));
    set_shown(key, !shown_now);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delete_tab_hides_and_add_tab_brings_back() {
        let (a, b, gone) = (1 as HWND, 2 as HWND, 3 as HWND);
        let alive = |x: HWND| x != gone;
        let mut skip = vec![];
        assert!(taskband(&mut skip, 2, a, alive)); // DeleteTab
        assert!(!taskband(&mut skip, 2, a, alive)); // again (Tauri repeats it on TaskbarCreated): nothing new
        assert!(!taskband(&mut skip, 1, b, alive)); // AddTab of a window that kept its button
        assert!(!taskband(&mut skip, 2, gone, alive)); // a closed window
        assert!(!taskband(&mut skip, 4, a, alive)); // ActivateTab and the rest change nothing
        assert_eq!(skip, [a]);
        assert!(taskband(&mut skip, 1, a, alive)); // AddTab
        assert!(skip.is_empty());
        skip.push(gone);
        assert!(!taskband(&mut skip, 1, b, alive));
        assert!(skip.is_empty(), "closed windows are forgotten");
    }

    #[test]
    fn tray_slot_matches_guid_or_hwnd_uid() {
        let ga = [1u8; 16];
        let gb = [2u8; 16];
        let items = vec![(100, 0, ga), (100, 0, gb), (200, 7, [0; 16])];
        // Distinguishes multiple icons on the same hwnd/uid by GUID
        assert_eq!(find_tray_slot(&items, 100, 0, gb, true), Some(1));
        // NIM_SETVERSION / NIM_MODIFY omitting NIF_GUID matches by (hwnd, uid)
        assert_eq!(find_tray_slot(&items, 200, 7, [0; 16], false), Some(2));
        assert_eq!(find_tray_slot(&items, 100, 0, [0; 16], false), Some(0));
        // Unknown GUID + already GUID-tagged entry does not hijack it
        assert_eq!(find_tray_slot(&items, 100, 0, [9u8; 16], true), None);
    }

    #[test]
    fn bar_idx_follows_user_order_and_skips_hidden() {
        let entries = [("a.exe", false), ("b.exe", true), ("c.exe", false), ("d.exe", false)];
        let shown = vec!["d.exe".to_string(), "b.exe".to_string(), "a.exe".to_string()];
        assert_eq!(bar_idx_from(&entries, &shown), vec![3, 0]);
    }

    #[test]
    fn parse_tray_rect_query_handles_shell_variants() {
        let mut v1 = vec![0u8; 32];
        v1[0..4].copy_from_slice(&1u32.to_le_bytes());
        v1[8..12].copy_from_slice(&0x1234u32.to_le_bytes());
        v1[12..16].copy_from_slice(&7u32.to_le_bytes());
        v1[16..32].copy_from_slice(&[9u8; 16]);
        assert_eq!(parse_tray_rect_query(&v1), Some((1, 0x1234, 7, [9u8; 16], true)));

        let mut v2 = vec![0u8; 36];
        v2[0..4].copy_from_slice(&32u32.to_le_bytes());
        v2[4..8].copy_from_slice(&2u32.to_le_bytes());
        v2[12..16].copy_from_slice(&0x5678u32.to_le_bytes());
        v2[16..20].copy_from_slice(&11u32.to_le_bytes());
        assert_eq!(parse_tray_rect_query(&v2), Some((2, 0x5678, 11, [0u8; 16], false)));
    }
}

// ---------- tray overflow flyout (the chevron): every icon, click / right click work as in the real tray ----------
