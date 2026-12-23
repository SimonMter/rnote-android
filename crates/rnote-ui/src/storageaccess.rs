//! Asks for the "All files access" permission of Android, without which the workspace browser
//! only shows the files the app created itself.

use crate::RnAppWindow;
use adw::prelude::*;
use gettextrs::gettext;
use gtk4::{glib, glib::clone, glib::translate::ToGlibPtr};
use tracing::error;

// implemented in build-aux/android/storage_access.c
unsafe extern "C" {
    fn rnote_android_has_all_files_access() -> glib::ffi::gboolean;
    fn rnote_android_request_all_files_access(native: *mut gtk4::ffi::GtkNative);
}

fn has_access() -> bool {
    // SAFETY: called on the GTK thread after GTK got initialized
    unsafe { rnote_android_has_all_files_access() != glib::ffi::GFALSE }
}

/// Explains why the access is needed and offers to open the settings, only on the first start.
pub(crate) fn ask_once(appwindow: &RnAppWindow) {
    const ASKED_KEY: &str = "android-storage-access-asked";

    let Some(settings) = appwindow.app().app_settings() else {
        return;
    };
    if settings.boolean(ASKED_KEY) || has_access() {
        return;
    }

    let dialog = adw::AlertDialog::new(
        Some(&gettext("Allow Access to Your Files?")),
        Some(&gettext(
            "To show all documents in your folders, Rnote needs the \"All files access\" permission. You can change this at any time in the system settings.",
        )),
    );
    dialog.add_responses(&[
        ("cancel", &gettext("Not Now")),
        ("settings", &gettext("Open Settings")),
    ]);
    dialog.set_response_appearance("settings", adw::ResponseAppearance::Suggested);
    dialog.set_default_response(Some("settings"));
    dialog.set_close_response("cancel");
    dialog.connect_response(
        None,
        clone!(
            #[weak]
            appwindow,
            move |_, response| {
                if let Err(err) = settings.set_boolean(ASKED_KEY, true) {
                    error!("Saving `{ASKED_KEY}` to settings failed, Err: {err:?}");
                }
                if response == "settings" {
                    let native = appwindow.upcast_ref::<gtk4::Native>();
                    // SAFETY: the pointer is valid for the duration of the call
                    unsafe { rnote_android_request_all_files_access(native.to_glib_none().0) };
                    refresh_once_granted(&appwindow);
                }
            }
        ),
    );
    dialog.present(Some(appwindow));
}

/// Reloads the workspace browser when the access got granted.
fn refresh_once_granted(appwindow: &RnAppWindow) {
    glib::timeout_add_seconds_local(
        1,
        clone!(
            #[weak]
            appwindow,
            #[upgrade_or]
            glib::ControlFlow::Break,
            move || {
                if !has_access() {
                    return glib::ControlFlow::Continue;
                }
                let workspacebrowser = appwindow.sidebar().workspacebrowser();
                workspacebrowser.set_dir_list_file(None);
                workspacebrowser.refresh_dir_list_selected_workspace();
                glib::ControlFlow::Break
            }
        ),
    );
}
