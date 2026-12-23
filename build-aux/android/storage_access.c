/* "All files access", without which Android hides the files in the shared
 * storage that the app did not create itself. */
#include <gtk/gtk.h>
#include <gdk/android/gdkandroid.h>

gboolean rnote_android_has_all_files_access (void);
void rnote_android_request_all_files_access (GtkNative *native);

gboolean
rnote_android_has_all_files_access (void)
{
  JNIEnv *env = gdk_android_display_get_env (gdk_display_get_default ());
  (*env)->PushLocalFrame (env, 1);

  jclass environment = (*env)->FindClass (env, "android/os/Environment");
  jmethodID is_manager = (*env)->GetStaticMethodID (env, environment, "isExternalStorageManager", "()Z");
  gboolean has_access = (*env)->CallStaticBooleanMethod (env, environment, is_manager);

  (*env)->PopLocalFrame (env, NULL);
  return has_access;
}

/* Opens the system settings page where the user can grant the access */
void
rnote_android_request_all_files_access (GtkNative *native)
{
  GdkAndroidToplevel *toplevel = GDK_ANDROID_TOPLEVEL (gtk_native_get_surface (native));
  JNIEnv *env = gdk_android_display_get_env (gdk_display_get_default ());
  (*env)->PushLocalFrame (env, 8);

  jobject activity = gdk_android_toplevel_get_activity (toplevel);
  jclass context = (*env)->FindClass (env, "android/content/Context");
  jmethodID get_package_name = (*env)->GetMethodID (env, context, "getPackageName", "()Ljava/lang/String;");
  jobject package = (*env)->CallObjectMethod (env, activity, get_package_name);

  jclass uri_class = (*env)->FindClass (env, "android/net/Uri");
  jmethodID from_parts = (*env)->GetStaticMethodID (env, uri_class, "fromParts",
                                                    "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Landroid/net/Uri;");
  jobject uri = (*env)->CallStaticObjectMethod (env, uri_class, from_parts,
                                                (*env)->NewStringUTF (env, "package"), package, NULL);

  jclass intent_class = (*env)->FindClass (env, "android/content/Intent");
  jmethodID intent_new = (*env)->GetMethodID (env, intent_class, "<init>",
                                              "(Ljava/lang/String;Landroid/net/Uri;)V");
  jobject intent = (*env)->NewObject (env, intent_class, intent_new,
                                      (*env)->NewStringUTF (env, "android.settings.MANAGE_APP_ALL_FILES_ACCESS_PERMISSION"),
                                      uri);

  GError *error = NULL;
  if (!gdk_android_toplevel_launch_activity (toplevel, intent, &error))
    {
      g_warning ("Unable to open the settings: %s", error->message);
      g_error_free (error);
    }

  (*env)->PopLocalFrame (env, NULL);
}
