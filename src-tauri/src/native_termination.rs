//! Bridge AppKit termination to the same save handshake as the custom Quit menu.
//! Tao 0.34.5 implements applicationWillTerminate: but not applicationShouldTerminate:.
//! Keep its delegate and all existing methods; add only the missing veto callback.
use objc2::{class, msg_send, sel, MainThreadMarker};
use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
use std::sync::OnceLock;

static APP: OnceLock<tauri::AppHandle> = OnceLock::new();

pub fn install(app: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    MainThreadMarker::new().ok_or("Native termination setup must run on the main thread")?;
    // SAFETY: setup runs on AppKit's main thread. NSApplication owns the delegate;
    // we neither replace it nor change its layout or any existing implementation.
    unsafe {
        let application: &AnyObject = msg_send![class!(NSApplication), sharedApplication];
        let delegate: Option<&AnyObject> = msg_send![application, delegate];
        let delegate = delegate.ok_or("Missing AppKit application delegate")?;
        let class = delegate.class();
        let selector = sel!(applicationShouldTerminate:);
        if class.instance_method(selector).is_some() {
            return Err("AppKit termination callback already exists; review runtime integration".into());
        }
        APP.set(app.clone()).map_err(|_| "Native termination bridge already installed")?;
        // NSApplicationTerminateReply is NSUInteger on both supported 64-bit targets.
        let callback: extern "C" fn(&AnyObject, Sel, &AnyObject) -> usize = should_terminate;
        let added = objc2::ffi::class_addMethod(
            class as *const AnyClass as *mut AnyClass,
            selector,
            std::mem::transmute::<extern "C" fn(&AnyObject, Sel, &AnyObject) -> usize, Imp>(callback),
            c"Q@:@".as_ptr(),
        );
        if !added.as_bool() {
            return Err("Could not install AppKit termination callback".into());
        }
    }
    Ok(())
}

extern "C" fn should_terminate(_: &AnyObject, _: Sel, _: &AnyObject) -> usize {
    if crate::shutdown::is_exiting() {
        return 1; // NSTerminateNow: save handshake already succeeded.
    }
    if let Some(app) = APP.get() {
        crate::shutdown::request_quit(app);
    }
    // NSTerminateCancel keeps the normal run loop alive for renderer save replies.
    // The existing handshake calls app.exit only after every save succeeds.
    0
}
