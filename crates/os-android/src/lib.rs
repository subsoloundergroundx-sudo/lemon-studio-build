//! Android entry point for Suwave Studio: hands the native activity to the real app (os_app), so the Android
//! build runs the same interface and engine as the desktop one.

#![cfg(target_os = "android")]

use android_activity::AndroidApp;

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    let _ = os_app::ANDROID_APP.set(app);
    os_app::main_entry();
}