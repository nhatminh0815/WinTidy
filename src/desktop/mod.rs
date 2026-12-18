//! Native, read-only WinTidy GUI. Win32 handles stay on the UI thread except
//! for the synchronized notification target, which carries no borrowed data.
use std::cell::RefCell;
use std::io;
use std::mem::size_of;
use std::process::ExitCode;
use std::ptr::{null, null_mut};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{COLOR_WINDOW, DEFAULT_GUI_FONT, GetStockObject, HBRUSH};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus};
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::{PCWSTR, w};

const SCAN_ID: usize = 100;
const SCAN_COMPLETE: u32 = WM_APP + 1;
const INITIAL_STATUS: &str = "Ready. Choose Scan to review this PC. Nothing will change.";
const COMPLETE_STATUS: &str = "Scan complete. This inventory is read-only.";
type ScanResult = io::Result<String>;

#[derive(Clone, Copy)]
struct Controls {
    scan: HWND,
    status: HWND,
    output: HWND,
}

struct Ui {
    controls: Controls,
    notification: Arc<Mutex<Option<usize>>>,
    result: Option<mpsc::Receiver<ScanResult>>,
}

thread_local! {
    static UI: RefCell<Option<Ui>> = const { RefCell::new(None) };
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16()
        .map(|ch| if ch == 0 { 0xfffd } else { ch })
        .chain([0])
        .collect()
}

fn set_text(window: HWND, text: &str) {
    // SAFETY: only called on the UI thread with a live control handle. Win32 copies the string.
    unsafe { SetWindowTextW(window, wide(text).as_ptr()) };
}

fn layout(window: HWND, controls: Controls) {
    let mut bounds = RECT::default();
    // SAFETY: handles are live on this thread, and bounds is writable stack storage.
    unsafe {
        if GetClientRect(window, &mut bounds) == 0 {
            return;
        }
        let width = bounds.right - bounds.left;
        let height = bounds.bottom - bounds.top;
        MoveWindow(controls.scan, 12, 12, 108, 30, 1);
        MoveWindow(controls.status, 132, 17, (width - 144).max(0), 22, 1);
        MoveWindow(
            controls.output,
            12,
            54,
            (width - 24).max(0),
            (height - 66).max(0),
            1,
        );
    }
}

fn request_scan() {
    let prepared = UI.with_borrow_mut(|state| {
        let ui = state.as_mut()?;
        if ui.result.is_some() {
            return None;
        }
        let (send, receive) = mpsc::sync_channel(1);
        ui.result = Some(receive);
        Some((ui.controls, Arc::clone(&ui.notification), send))
    });
    let Some((controls, notification, send)) = prepared else {
        return;
    };
    set_text(controls.status, "Scanning apps and startup entries...");
    // SAFETY: the button is a live UI-thread window; the borrow of UI state has ended.
    unsafe { EnableWindow(controls.scan, 0) };
    let worker = thread::Builder::new()
        .name("wintidy-scan".into())
        .spawn(move || {
            let result = std::panic::catch_unwind(scan_text).unwrap_or_else(|_| {
                Err(io::Error::other(
                    "The inventory worker stopped unexpectedly.",
                ))
            });
            if send.send(result).is_ok() {
                let target = notification
                    .lock()
                    .unwrap_or_else(|error| error.into_inner());
                if let Some(window) = *target {
                    // SAFETY: WM_DESTROY clears the target under the same lock. No pointer is posted.
                    unsafe { PostMessageW(window as HWND, SCAN_COMPLETE, 0, 0) };
                }
            }
        });
    if worker.is_err() {
        UI.with_borrow_mut(|state| {
            if let Some(ui) = state.as_mut() {
                ui.result = None;
            }
        });
        set_text(controls.status, "Could not start the inventory worker.");
        // SAFETY: the live button is owned by this UI thread.
        unsafe { EnableWindow(controls.scan, 1) };
    }
}

fn scan_text() -> ScanResult {
    let mut stdout = Vec::new();
    wintidy::scan(false, &mut stdout)?;
    // The EDIT control uses CRLF. The shared scanner writes UTF-8.
    let text = String::from_utf8(stdout).map_err(io::Error::other)?;
    Ok(text.replace('\n', "\r\n"))
}

fn show_result() {
    let completed = UI.with_borrow_mut(|state| {
        let ui = state.as_mut()?;
        let result = ui.result.as_ref()?.try_recv().ok()?;
        ui.result = None;
        Some((ui.controls, result))
    });
    let Some((controls, result)) = completed else {
        return;
    };
    match result {
        Ok(text) => {
            set_text(controls.output, &text);
            set_text(controls.status, COMPLETE_STATUS);
        }
        Err(error) => {
            set_text(controls.output, &format!("Scan failed: {error}"));
            set_text(controls.status, "Scan failed. No settings were changed.");
        }
    }
    // SAFETY: control handles are live, and no UI state is borrowed.
    unsafe {
        EnableWindow(controls.scan, 1);
        SetFocus(controls.scan);
    }
}

unsafe extern "system" fn window_proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_SIZE => {
            if let Some(controls) = UI.with_borrow(|state| state.as_ref().map(|ui| ui.controls)) {
                layout(window, controls);
            }
            0
        }
        WM_COMMAND if (wp & 0xffff) == SCAN_ID && (wp >> 16) == BN_CLICKED as usize => {
            request_scan();
            0
        }
        SCAN_COMPLETE => {
            show_result();
            0
        }
        WM_DESTROY => {
            if let Some(ui) = UI.with_borrow_mut(Option::take) {
                let mut target = ui
                    .notification
                    .lock()
                    .unwrap_or_else(|error| error.into_inner());
                *target = None;
            }
            // SAFETY: this is the only top-level window; end its owning thread's message loop.
            unsafe { PostQuitMessage(0) };
            0
        }
        // SAFETY: forward the untouched message and parameters to the default window procedure.
        _ => unsafe { DefWindowProcW(window, msg, wp, lp) },
    }
}

fn create_window() -> io::Result<HWND> {
    // SAFETY: all window classes and strings are static, pointers are null where
    // documented as optional, and the callback does not take borrowed pointers.
    unsafe {
        let instance = GetModuleHandleW(null());
        if instance.is_null() {
            return Err(io::Error::last_os_error());
        }
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_WINDOW as usize + 1) as HBRUSH,
            lpszClassName: w!("WinTidyReadOnly"),
            ..Default::default()
        };
        if RegisterClassExW(&class) == 0 {
            return Err(io::Error::last_os_error());
        }
        let parent = CreateWindowExW(
            WS_EX_CONTROLPARENT,
            class.lpszClassName,
            w!("WinTidy | Read-only inventory"),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            760,
            560,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if parent.is_null() {
            return Err(io::Error::last_os_error());
        }
        let child = |class: PCWSTR, text: PCWSTR, style, id: usize| {
            CreateWindowExW(
                0,
                class,
                text,
                WS_CHILD | WS_VISIBLE | style,
                0,
                0,
                0,
                0,
                parent,
                id as _,
                instance,
                null(),
            )
        };
        let controls = Controls {
            scan: child(
                w!("BUTTON"),
                w!("&Scan"),
                WS_TABSTOP | BS_PUSHBUTTON as u32,
                SCAN_ID,
            ),
            status: child(w!("STATIC"), w!(""), 0, 0),
            output: child(
                w!("EDIT"),
                w!(""),
                WS_TABSTOP
                    | WS_BORDER
                    | WS_VSCROLL
                    | (ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32,
                0,
            ),
        };
        if [controls.scan, controls.status, controls.output]
            .iter()
            .any(|handle| handle.is_null())
        {
            let error = io::Error::last_os_error();
            DestroyWindow(parent);
            return Err(error);
        }
        let font = GetStockObject(DEFAULT_GUI_FONT);
        for handle in [controls.scan, controls.status, controls.output] {
            SendMessageW(handle, WM_SETFONT, font as usize, 1);
        }
        UI.with_borrow_mut(|state| {
            *state = Some(Ui {
                controls,
                notification: Arc::new(Mutex::new(Some(parent as usize))),
                result: None,
            })
        });
        layout(parent, controls);
        set_text(controls.status, INITIAL_STATUS);
        set_text(
            controls.output,
            "Click Scan to list registered desktop apps and common startup entries.\r\nWinTidy does not disable or remove anything.",
        );
        Ok(parent)
    }
}

pub(super) fn run() -> ExitCode {
    // SAFETY: the main thread owns the window and runs its event loop. No scan is
    // started until the user presses Scan, and GetMessageW blocks when idle.
    unsafe {
        let parent = match create_window() {
            Ok(parent) => parent,
            Err(error) => {
                MessageBoxW(
                    null_mut(),
                    wide(&error.to_string()).as_ptr(),
                    w!("WinTidy could not open"),
                    MB_OK | MB_ICONERROR,
                );
                return ExitCode::FAILURE;
            }
        };
        ShowWindow(parent, SW_SHOW);
        if let Some(controls) = UI.with_borrow(|state| state.as_ref().map(|ui| ui.controls)) {
            SetFocus(controls.scan);
        }
        let mut msg = MSG::default();
        loop {
            match GetMessageW(&mut msg, null_mut(), 0, 0) {
                -1 => return ExitCode::FAILURE,
                0 => return ExitCode::SUCCESS,
                _ if IsDialogMessageW(parent, &msg) == 0 => {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn text(window: HWND) -> String {
        let mut chars = [0; 320];
        // SAFETY: test reads text from a live window on its owning thread into a writable array.
        let written = unsafe { GetWindowTextW(window, chars.as_mut_ptr(), chars.len() as i32) };
        String::from_utf16_lossy(&chars[..written as usize])
    }

    #[test]
    fn native_window_is_lazy_and_displays_a_scan_outcome() {
        let parent = create_window().expect("create Win32 window");
        let controls = UI.with_borrow(|state| state.as_ref().unwrap().controls);
        assert_eq!(text(controls.status), INITIAL_STATUS);
        assert!(UI.with_borrow(|state| state.as_ref().unwrap().result.is_none()));
        // SAFETY: send the same notification as the native button, to its owning UI thread.
        unsafe { SendMessageW(parent, WM_COMMAND, SCAN_ID, controls.scan as isize) };
        let limit = Instant::now() + Duration::from_secs(8);
        while UI.with_borrow(|state| state.as_ref().unwrap().result.is_some())
            && Instant::now() < limit
        {
            let mut msg = MSG::default();
            // SAFETY: the test pumps only its own live window and completion message.
            unsafe {
                if PeekMessageW(&mut msg, parent, SCAN_COMPLETE, SCAN_COMPLETE, PM_REMOVE) != 0 {
                    DispatchMessageW(&msg);
                }
            }
            thread::sleep(Duration::from_millis(5));
        }
        let output = text(controls.output);
        let status = text(controls.status);
        // SAFETY: destroy the test window from its owning thread.
        unsafe { DestroyWindow(parent) };
        if status == COMPLETE_STATUS {
            assert!(output.contains("Startup entries:"));
        } else {
            // Hosted Windows Server is intentionally unsupported by the inventory scanner.
            assert_eq!(status, "Scan failed. No settings were changed.");
            assert!(output.contains("Scanning requires Windows 11"));
        }
    }
}
