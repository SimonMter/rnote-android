/* The Android glue of GTK calls main() of the application library. */
int rnote_android_main(void);

int main(void)
{
    return rnote_android_main();
}
