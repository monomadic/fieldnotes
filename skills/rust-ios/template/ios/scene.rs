//! iPad window setup. winit 0.30 still constructs a window without a scene.
use anyhow::Result;
use winit::window::Window;

/// winit 0.30 creates its UIWindow with initWithFrame. Attach it to our single
/// UIWindowScene before creating the Metal surface.
pub fn attach(window: &Window) -> Result<()> {
    use objc2::{class, msg_send, runtime::AnyObject};
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let RawWindowHandle::UiKit(handle) = window.window_handle()?.as_raw() else {
        anyhow::bail!("expected UIKit window");
    };
    // SAFETY: called on the main thread in resumed. The borrowed UIView lives
    // with the winit window. No UIKit pointers escape this call.
    unsafe {
        let view = handle.ui_view.cast::<AnyObject>().as_ptr();
        let native: *mut AnyObject = msg_send![view, window];
        let app: *mut AnyObject = msg_send![class!(UIApplication), sharedApplication];
        let scenes: *mut AnyObject = msg_send![app, connectedScenes];
        let scene: *mut AnyObject = msg_send![scenes, anyObject];
        anyhow::ensure!(
            !native.is_null() && !scene.is_null(),
            "no active iPad scene"
        );
        let _: () = msg_send![native, setWindowScene: scene];
        let _: () = msg_send![native, makeKeyAndVisible];
    }
    Ok(())
}
