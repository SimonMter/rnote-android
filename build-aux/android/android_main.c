#include <stdlib.h>

/* The Android glue of GTK calls main() of the application library. */
int rnote_android_main(void);

int main(void)
{
    /* GLib would fall back to keeping the settings in memory only */
    setenv("GSETTINGS_BACKEND", "keyfile", 1);
    return rnote_android_main();
}
