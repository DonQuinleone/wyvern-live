use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSFloatingWindowLevel, NSPanel, NSScreen,
    NSScreenSaverWindowLevel, NSView, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, ns_string};

pub const SMALL: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(640.0, 360.0));

pub fn displays(mtm: MainThreadMarker) -> Vec<String> {
    let screens = NSScreen::screens(mtm);
    screens
        .iter()
        .map(|s| s.localizedName().to_string())
        .collect()
}

pub struct Window {
    panel: Retained<NSPanel>,
    covers: bool,
}

impl Window {
    /// The window itself is replaced when it goes from one kind to the other, as a change of
    /// style leaves traces of the old one.
    pub fn place(old: Option<Self>, display: Option<&str>, view: &NSView) -> Self {
        let mtm = view.mtm();
        let screens = NSScreen::screens(mtm);
        let screen = display.and_then(|name| {
            screens
                .iter()
                .find(|s| s.localizedName().to_string() == name)
        });
        let covers = screen.is_some();
        let window = match old {
            Some(old) if old.covers == covers => old,
            old => {
                let new = Self::open(covers, view);
                drop(old);
                new
            }
        };
        if let Some(screen) = screen {
            window.panel.setFrame_display(screen.frame(), true);
        }
        window.panel.orderFrontRegardless();
        window
    }

    fn open(covers: bool, view: &NSView) -> Self {
        // A panel that does not activate its application may stand in front of another's full
        // screen, and takes no focus when clicked.
        let style = if covers {
            NSWindowStyleMask::Borderless
        } else {
            NSWindowStyleMask::Titled | NSWindowStyleMask::Resizable
        };
        let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(view.mtm()),
            SMALL,
            style | NSWindowStyleMask::NonactivatingPanel,
            NSBackingStoreType::Buffered,
            false,
        );
        // SAFETY: it is held here, so closing must not free it.
        unsafe { panel.setReleasedWhenClosed(false) };
        panel.setTitle(ns_string!("Screen"));
        panel.setBackgroundColor(Some(&NSColor::blackColor()));
        panel.setHidesOnDeactivate(false);
        panel.setHasShadow(!covers);
        panel.setIgnoresMouseEvents(covers);
        panel.setLevel(if covers {
            NSScreenSaverWindowLevel
        } else {
            NSFloatingWindowLevel
        });
        panel.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
        panel.setContentView(Some(view));
        if !covers {
            panel.center();
        }
        Self { panel, covers }
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        self.panel.close();
    }
}
