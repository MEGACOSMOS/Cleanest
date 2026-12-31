//! Running the wizard of an uninstaller where nobody sees it.
//!
//! It opens on a desktop of its own, like the one Windows switches to for the lock screen, which is
//! never shown. A thread that belongs to that desktop reads the windows there and presses what
//! [`buttons`] chooses, until the uninstaller ends or stops moving forward.

use super::buttons::{self, Choice, Control, Dialog, Kind};
use crate::command::Command;
use crate::platform::process::{self, Tree};
use crate::platform::{from_wide, wide};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, TryLockError};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{GENERIC_ALL, HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::System::StationsAndDesktops::{
    CloseDesktop, CreateDesktopW, DESKTOP_CONTROL_FLAGS, EnumDesktopWindows, HDESK,
    SetThreadDesktop,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::{
    CUIAutomation8, IUIAutomation2, IUIAutomationCacheRequest, IUIAutomationCondition,
    IUIAutomationElement, IUIAutomationInvokePattern, IUIAutomationSelectionItemPattern,
    IUIAutomationTogglePattern, TreeScope_Subtree,
    UIA_ButtonControlTypeId, UIA_CONTROLTYPE_ID, UIA_CheckBoxControlTypeId,
    UIA_ControlTypePropertyId, UIA_DocumentControlTypeId, UIA_InvokePatternId,
    UIA_IsEnabledPropertyId, UIA_IsOffscreenPropertyId, UIA_NamePropertyId,
    UIA_NativeWindowHandlePropertyId, UIA_ProgressBarControlTypeId, UIA_RadioButtonControlTypeId,
    UIA_RangeValueValuePropertyId, UIA_SelectionItemIsSelectedPropertyId,
    UIA_SelectionItemPatternId, UIA_SplitButtonControlTypeId, UIA_TextControlTypeId,
    UIA_TitleBarControlTypeId, UIA_TogglePatternId, UIA_ToggleToggleStatePropertyId,
};
use windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
use windows::Win32::UI::WindowsAndMessaging::{
    BM_CLICK, BN_CLICKED, GetClassNameW, GetDlgCtrlID, GetParent, IsWindowVisible,
    PostMessageW, WM_COMMAND,
};
use windows::core::{BOOL, BSTR, PCWSTR, Result};

const POLL: Duration = Duration::from_millis(400);
const SETTLE: Duration = Duration::from_millis(100);
/// Something that never settles, such as a countdown, does not get more than this.
const LIMIT: Duration = Duration::from_secs(30 * 60);
/// How long a button has to show some effect before it is pressed again, and how many times that
/// is worth it.
const RETRY: Duration = Duration::from_secs(2);
const ATTEMPTS: u32 = 4;

#[derive(Clone, Copy)]
struct Patience {
    /// An uninstaller that does nothing for this long waits for someone.
    working: Duration,
    /// The same when it is asking something that [`buttons`] has no answer for.
    asking: Duration,
    /// The same once the application is gone, when only a farewell can be left.
    gone: Duration,
}

const PATIENCE: Patience = Patience {
    working: Duration::from_secs(45),
    asking: Duration::from_secs(8),
    gone: Duration::from_secs(10),
};

#[derive(Debug)]
pub enum End {
    /// It ended with this code. `restart` means that it wanted to restart Windows.
    Finished { code: u32, restart: bool },
    /// It could not be led to the end, so it was stopped.
    Stuck,
    Stopped,
    NotStarted(windows::core::Error),
}

/// Runs an uninstaller out of sight, and answers it. `gone` says whether the application is no
/// longer installed.
pub fn run(
    command: &Command,
    gone: &(dyn Fn() -> bool + Sync),
    stopped: &(dyn Fn() -> bool + Sync),
) -> End {
    run_for(PATIENCE, command, gone, stopped)
}

fn run_for(
    patience: Patience,
    command: &Command,
    gone: &(dyn Fn() -> bool + Sync),
    stopped: &(dyn Fn() -> bool + Sync),
) -> End {
    // UI Automation only works on one desktop at a time.
    static TURN: Mutex<()> = Mutex::new(());
    let _turn = loop {
        match TURN.try_lock() {
            Ok(turn) => break turn,
            Err(TryLockError::Poisoned(error)) => break error.into_inner(),
            Err(TryLockError::WouldBlock) if stopped() => return End::Stopped,
            Err(TryLockError::WouldBlock) => std::thread::sleep(POLL),
        }
    };
    // A thread can only change desktops before it has windows, so it needs to be a new one.
    std::thread::scope(|scope| {
        scope
            .spawn(|| match Desktop::enter() {
                Ok(desktop) => lead(&desktop, patience, command, gone, stopped),
                Err(error) => End::NotStarted(error),
            })
            .join()
            .unwrap_or(End::Stuck)
    })
}

fn lead(
    desktop: &Desktop,
    patience: Patience,
    command: &Command,
    gone: &dyn Fn() -> bool,
    stopped: &dyn Fn() -> bool,
) -> End {
    let tree = match Tree::spawn_on_desktop(command, &desktop.name) {
        Ok(tree) => tree,
        Err(error) => return End::NotStarted(error),
    };
    let start = Instant::now();
    let mut still_since = Instant::now();
    let mut last_state = 0;
    let mut last_activity = 0;
    let mut pressed = HashMap::<u64, (u32, Instant)>::new();
    let mut restart = false;
    let mut code = None;
    loop {
        code = code.or_else(|| tree.wait(Duration::ZERO));
        // Some open a web page to say goodbye, in a browser that nobody would see or close.
        if let Some(code) = code
            && (!tree.has_descendants() || only_browsers(&tree.programs()))
        {
            tree.kill();
            return End::Finished { code, restart };
        }
        if stopped() {
            tree.kill();
            return End::Stopped;
        }

        // Counted from the end of the previous turn, as reading a window makes its owner work.
        let busy = tree.activity() != last_activity || process::is_installer_busy();
        let pages = desktop.read();
        let state = digest(&pages.iter().map(|page| &page.dialog).collect::<Vec<_>>());
        if busy || state != last_state {
            still_since = Instant::now();
            last_state = state;
        }
        let mut repeats = false;
        let mut answered = false;
        for page in &pages {
            let choice = buttons::choose(&page.dialog, busy);
            restart |= choice.restart;
            let Choice { control: Some(control), .. } = choice else {
                continue;
            };
            answered = true;
            let (times, last) = pressed
                .entry(digest(&(&page.dialog, control)))
                .or_insert_with(|| (0, start));
            if *times > 0 && last.elapsed() < RETRY {
                continue;
            }
            if *times >= ATTEMPTS {
                repeats = true;
                continue;
            }
            desktop.press(&page.elements[control], page.dialog.controls[control].kind, *times);
            *times += 1;
            *last = Instant::now();
        }

        let gone = gone();
        let limit = if gone {
            patience.gone
        } else if !answered && pages.iter().any(|page| page.dialog.asks()) {
            patience.asking
        } else {
            patience.working
        };
        if still_since.elapsed() > limit || start.elapsed() > LIMIT || (repeats && !busy) {
            tree.kill();
            return if gone {
                End::Finished { code: code.unwrap_or(0), restart }
            } else {
                End::Stuck
            };
        }
        // Letting go of what was read is also work for them, and takes a moment.
        drop(pages);
        std::thread::sleep(SETTLE);
        last_activity = tree.activity();
        std::thread::sleep(POLL - SETTLE);
    }
}

fn only_browsers(programs: &[PathBuf]) -> bool {
    const BROWSERS: [&str; 7] = [
        "msedge.exe", "chrome.exe", "firefox.exe", "brave.exe", "opera.exe", "vivaldi.exe",
        "iexplore.exe",
    ];
    !programs.is_empty()
        && programs.iter().all(|program| {
            let name = program.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
            BROWSERS.contains(&name.as_str())
        })
}

fn digest(value: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// One window, and the elements its controls were read from, in the same order.
struct Page {
    dialog: Dialog,
    elements: Vec<IUIAutomationElement>,
}

/// A desktop that is never shown, with the current thread in it.
struct Desktop {
    name: String,
    automation: Option<Automation>,
    handle: HDESK,
}

struct Automation {
    client: IUIAutomation2,
    request: IUIAutomationCacheRequest,
    condition: IUIAutomationCondition,
}

impl Desktop {
    fn enter() -> Result<Self> {
        static NUMBER: AtomicU32 = AtomicU32::new(1);
        let number = NUMBER.fetch_add(1, Ordering::Relaxed);
        let name = format!("Cleanest-{}-{number}", std::process::id());
        let wide_name = wide(&name);
        unsafe {
            let handle = CreateDesktopW(
                PCWSTR(wide_name.as_ptr()),
                PCWSTR::null(),
                None,
                DESKTOP_CONTROL_FLAGS(0),
                GENERIC_ALL.0,
                None,
            )?;
            let mut desktop = Self { name, automation: None, handle };
            SetThreadDesktop(handle)?;
            CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
            desktop.automation = Some(Automation::new()?);
            Ok(desktop)
        }
    }

    /// Reads every window that can be used.
    fn read(&self) -> Vec<Page> {
        let mut windows = Vec::<HWND>::new();
        let list = LPARAM(std::ptr::from_mut(&mut windows) as isize);
        _ = unsafe { EnumDesktopWindows(Some(self.handle), Some(collect), list) };
        let Some(automation) = &self.automation else {
            return Vec::new();
        };
        windows
            .into_iter()
            // One that is disabled waits for the question another one asks.
            .filter(|&window| unsafe {
                IsWindowVisible(window).as_bool() && IsWindowEnabled(window).as_bool()
            })
            .filter_map(|window| automation.read(window).ok())
            .collect()
    }

    fn press(&self, element: &IUIAutomationElement, kind: Kind, attempt: u32) {
        let window = unsafe { element.CachedNativeWindowHandle() }.unwrap_or_default();
        let is_button = !window.is_invalid() && class(window).contains("button");
        // What works for one toolkit does nothing in another, so each attempt is different.
        match (is_button, attempt % 3) {
            (true, 0) => unsafe {
                _ = PostMessageW(Some(window), BM_CLICK, WPARAM(0), LPARAM(0));
            },
            (true, 1) => unsafe {
                // `BM_CLICK` may fail in a dialog that is not active.
                let id = GetDlgCtrlID(window) as usize & 0xffff | (BN_CLICKED as usize) << 16;
                let parent = GetParent(window).ok();
                _ = PostMessageW(parent, WM_COMMAND, WPARAM(id), LPARAM(window.0 as isize));
            },
            _ => _ = activate(element, kind),
        }
    }
}

impl Drop for Desktop {
    fn drop(&mut self) {
        if self.automation.take().is_some() {
            unsafe { CoUninitialize() };
        }
        // It cannot be closed while it is the one of this thread. Windows does it when the thread
        // ends, which is right after this.
        _ = unsafe { CloseDesktop(self.handle) };
    }
}

unsafe extern "system" fn collect(window: HWND, list: LPARAM) -> BOOL {
    unsafe { (*(list.0 as *mut Vec<HWND>)).push(window) };
    true.into()
}

fn class(window: HWND) -> String {
    let mut buffer = [0_u16; 256];
    unsafe { GetClassNameW(window, &mut buffer) };
    from_wide(&buffer).to_lowercase()
}

/// The start of a text, as licenses can be very long.
fn text(value: &BSTR) -> String {
    String::from_utf16_lossy(&value[..value.len().min(2000)])
}

fn activate(element: &IUIAutomationElement, kind: Kind) -> Result<()> {
    unsafe {
        match kind {
            Kind::Radio => element
                .GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId)?
                .Select(),
            Kind::Check => element
                .GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId)?
                .Toggle(),
            _ => element
                .GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)?
                .Invoke(),
        }
    }
}

const TYPES: [(UIA_CONTROLTYPE_ID, Kind); 7] = [
    (UIA_ButtonControlTypeId, Kind::Button),
    (UIA_SplitButtonControlTypeId, Kind::Button),
    (UIA_RadioButtonControlTypeId, Kind::Radio),
    (UIA_CheckBoxControlTypeId, Kind::Check),
    (UIA_TextControlTypeId, Kind::Text),
    (UIA_DocumentControlTypeId, Kind::Text),
    (UIA_ProgressBarControlTypeId, Kind::Progress),
];

impl Automation {
    fn new() -> Result<Self> {
        unsafe {
            let client: IUIAutomation2 =
                CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
            // An uninstaller that is busy may take long to answer, and there will be another turn.
            client.SetConnectionTimeout(1000)?;
            client.SetTransactionTimeout(2000)?;
            let request = client.CreateCacheRequest()?;
            for property in [
                UIA_NamePropertyId,
                UIA_ControlTypePropertyId,
                UIA_IsEnabledPropertyId,
                UIA_IsOffscreenPropertyId,
                UIA_NativeWindowHandlePropertyId,
                UIA_ToggleToggleStatePropertyId,
                UIA_SelectionItemIsSelectedPropertyId,
                UIA_RangeValueValuePropertyId,
            ] {
                request.AddProperty(property)?;
            }
            let conditions = TYPES
                .iter()
                .map(|(kind, _)| {
                    let value = VARIANT::from(kind.0);
                    client.CreatePropertyCondition(UIA_ControlTypePropertyId, &value).map(Some)
                })
                .collect::<Result<Vec<_>>>()?;
            let condition = client.CreateOrConditionFromNativeArray(&conditions)?;
            Ok(Self { client, request, condition })
        }
    }

    fn read(&self, window: HWND) -> Result<Page> {
        unsafe {
            let root = self.client.ElementFromHandleBuildCache(window, &self.request)?;
            let mut dialog = Dialog {
                title: text(&root.CachedName()?),
                controls: Vec::new(),
            };
            let mut elements = Vec::new();
            let found = root.FindAllBuildCache(TreeScope_Subtree, &self.condition, &self.request)?;
            for index in 0..found.Length()? {
                let element = found.GetElement(index)?;
                if let Some(control) = self.control(&element) {
                    dialog.controls.push(control);
                    elements.push(element);
                }
            }
            Ok(Page { dialog, elements })
        }
    }

    fn control(&self, element: &IUIAutomationElement) -> Option<Control> {
        unsafe {
            let id = element.CachedControlType().ok()?;
            let (_, kind) = *TYPES.iter().find(|(known, _)| *known == id)?;
            let window = element.CachedNativeWindowHandle().unwrap_or_default();
            let visible = if window.is_invalid() {
                !element.CachedIsOffscreen().is_ok_and(BOOL::as_bool)
            } else {
                IsWindowVisible(window).as_bool()
            };
            if !visible || (kind == Kind::Button && window.is_invalid() && self.is_caption(element))
            {
                return None;
            }
            let value = |property| element.GetCachedPropertyValue(property).ok();
            let label = match kind {
                // Its position, so that moving forward shows.
                Kind::Progress => value(UIA_RangeValueValuePropertyId)
                    .and_then(|value| f64::try_from(&value).ok())
                    .map(|value| value.to_string())
                    .unwrap_or_default(),
                _ => text(&element.CachedName().ok()?),
            };
            let checked = match kind {
                Kind::Radio => value(UIA_SelectionItemIsSelectedPropertyId)
                    .and_then(|value| bool::try_from(&value).ok())
                    .unwrap_or(false),
                Kind::Check => value(UIA_ToggleToggleStatePropertyId)
                    .and_then(|value| i32::try_from(&value).ok())
                    == Some(1),
                _ => false,
            };
            Some(Control {
                kind,
                label,
                enabled: element.CachedIsEnabled().is_ok_and(BOOL::as_bool),
                checked,
            })
        }
    }

    /// Whether it is one of the buttons in the title bar. Closing a window there gives up.
    fn is_caption(&self, element: &IUIAutomationElement) -> bool {
        unsafe {
            self.client
                .RawViewWalker()
                .and_then(|walker| walker.GetParentElement(element))
                .and_then(|parent| parent.CurrentControlType())
                .is_ok_and(|kind| kind == UIA_TitleBarControlTypeId)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A wizard written as a script. It removes `mark` to say that it did its work.
    struct Wizard {
        folder: PathBuf,
        command: Command,
    }

    impl Wizard {
        fn new(name: &str, script: &str) -> Self {
            let folder =
                std::env::temp_dir().join(format!("cleanest-wizard-{name}-{}", std::process::id()));
            std::fs::create_dir_all(&folder).unwrap();
            let mark = folder.join("mark");
            std::fs::write(&mark, "installed").unwrap();
            let file = folder.join("wizard.ps1");
            let common = include_str!("wizard.ps1");
            std::fs::write(&file, format!("\u{feff}{common}\n{script}")).unwrap();
            let args = format!(
                "-NoProfile -Sta -ExecutionPolicy Bypass -File \"{}\" \"{}\"",
                file.display(),
                mark.display()
            );
            Self { folder, command: Command::new("powershell.exe", args) }
        }

        fn run(&self) -> End {
            self.run_until(&|| false)
        }

        fn run_until(&self, stopped: &(dyn Fn() -> bool + Sync)) -> End {
            let mark = self.folder.join("mark");
            let patience = Patience {
                working: Duration::from_secs(60),
                asking: Duration::from_secs(2),
                gone: Duration::from_secs(2),
            };
            run_for(patience, &self.command, &|| !mark.exists(), stopped)
        }

        fn is_done(&self) -> bool {
            !self.folder.join("mark").exists()
        }
    }

    impl Drop for Wizard {
        fn drop(&mut self) {
            _ = std::fs::remove_dir_all(&self.folder);
        }
    }

    #[test]
    fn leads_a_wizard_to_the_end() {
        let wizard = Wizard::new(
            "forms",
            "Page 'Bem-vindo' 'Este assistente remove o Foo.' '&Seguinte >' 'Cancelar'
             Ask 'Tem a certeza de que quer remover o Foo?'
             Remove-Item $mark
             Page 'Foo' 'O Foo foi removido.' '&Concluir'
             exit 7",
        );
        let end = wizard.run();
        assert!(matches!(end, End::Finished { code: 7, restart: false }), "{end:?}");
        assert!(wizard.is_done());
    }

    #[test]
    fn leads_a_wizard_without_native_buttons() {
        let wizard = Wizard::new(
            "wpf",
            "Panel 'Uninstall Foo' 'Uninstall'
             Remove-Item $mark
             Panel 'Foo was removed' 'Close'",
        );
        let end = wizard.run();
        assert!(matches!(end, End::Finished { code: 0, restart: false }), "{end:?}");
        assert!(wizard.is_done());
    }

    #[test]
    fn stops_when_asked() {
        let wizard = Wizard::new("stopped", "while ($true) { Start-Sleep 1 }");
        let start = Instant::now();
        let end = wizard.run_until(&|| start.elapsed() > Duration::from_secs(1));
        assert!(matches!(end, End::Stopped), "{end:?}");
    }

    #[test]
    fn a_web_page_does_not_count_as_work() {
        let programs = |names: &[&str]| names.iter().map(PathBuf::from).collect::<Vec<_>>();
        assert!(only_browsers(&programs(&[r"C:\Edge\msedge.exe", r"C:\Edge\MSEDGE.exe"])));
        assert!(!only_browsers(&programs(&[r"C:\Edge\msedge.exe", r"C:\Foo\un.exe"])));
        assert!(!only_browsers(&programs(&[""])) && !only_browsers(&[]));
    }

    #[test]
    fn gives_up_on_a_wizard_that_does_not_move() {
        let stuck = Wizard::new("stuck", "Page 'Foo' 'Type the password' 'Validate' 'Cancel'");
        let repeats = Wizard::new("repeats", "while ($true) { Ask 'Remove Foo?' }");
        for wizard in [&stuck, &repeats] {
            let start = Instant::now();
            let end = wizard.run();
            assert!(matches!(end, End::Stuck), "{end:?}");
            assert!(!wizard.is_done());
            // A question without an answer does not need the patience for one that is working.
            assert!(start.elapsed() < Duration::from_secs(40));
        }
    }
}
