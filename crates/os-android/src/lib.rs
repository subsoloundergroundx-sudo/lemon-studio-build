//! Android entry point for Suwave Studio. First step: a native activity that starts,
//! handles lifecycle events and exits cleanly. The full interface is ported on top of this.

#![cfg(target_os = "android")]

use android_activity::{AndroidApp, MainEvent, PollEvent};
use std::time::Duration;

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    let mut running = true;
    while running {
        app.poll_events(Some(Duration::from_millis(100)), |event| {
            if let PollEvent::Main(MainEvent::Destroy) = event {
                running = false;
            }
        });
    }
}
