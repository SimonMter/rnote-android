# Android build of the UI, driven by pixiewood (see README.md)
root = meson.project_source_root()

datadir = 'share'
libdir = 'lib'

android_conf = configuration_data()
android_conf.set_quoted('APP_NAME', app_name)
android_conf.set_quoted('APP_NAME_CAPITALIZED', app_name_capitalized)
android_conf.set_quoted('APP_ID', base_id)
android_conf.set_quoted('APP_IDPATH', app_idpath)
android_conf.set_quoted('APP_VERSION', version)
android_conf.set_quoted('APP_VERSION_SUFFIX', '-android')
android_conf.set_quoted('APP_AUTHOR_NAME', app_author_name)
android_conf.set_quoted('APP_AUTHORS', app_authors)
android_conf.set_quoted('APP_WEBSITE', app_website)
android_conf.set_quoted('APP_REPO_URL', app_repo_url)
android_conf.set_quoted('APP_ISSUES_URL', app_issues_url)
android_conf.set_quoted('APP_SUPPORT_URL', app_support_url)
android_conf.set_quoted('APP_DONATE_URL', app_donate_url)
android_conf.set_quoted('PROFILE', 'default')
android_conf.set_quoted('GETTEXT_PACKAGE', app_name)
# unused on Android, the directories are looked up at runtime
android_conf.set_quoted('DATADIR', datadir)
android_conf.set_quoted('LIBDIR', libdir)
android_conf.set_quoted('LOCALEDIR', datadir / 'locale')
configure_file(
    input: root / 'crates/rnote-ui/src/config.rs.in',
    output: 'config.rs',
    configuration: android_conf,
)
run_command(
    find_program('install_config.py'),
    meson.current_build_dir() / 'config.rs',
    root / 'crates/rnote-ui/src/config.rs',
    check: true,
)

cc = meson.get_compiler('c')

# Everything the Rust crates link against
android_deps = [
    # gtk has to come first, it brings in most of the others as subprojects
    dependency('gtk4'),
    dependency('libadwaita-1'),
    dependency('glib-2.0'),
    dependency('gobject-2.0'),
    dependency('gio-2.0'),
    dependency('cairo'),
    dependency('cairo-gobject'),
    dependency('pango'),
    dependency('pangocairo'),
    dependency('gdk-pixbuf-2.0'),
    dependency('graphene-gobject-1.0'),
    cc.find_library('log'),
    cc.find_library('android'),
    cc.find_library('aaudio'),
    cc.find_library('m'),
]

# has to happen after the subprojects got set up and before they are compiled
run_command(find_program('patch_subprojects.py'), root, check: true)

rust_lib = custom_target(
    'rnote-rust',
    output: 'librnote.a',
    command: [
        find_program('cargo_android.py'),
        root,
        meson.project_build_root(),
        host_machine.cpu_family(),
        cc.cmd_array()[0],
        '@OUTPUT@',
    ],
    console: true,
    build_always_stale: true,
)

executable(
    app_name,
    'android_main.c',
    'storage_access.c',
    link_with: rust_lib,
    dependencies: android_deps,
    android_exe_type: 'application',
    install: true,
)

# pixiewood generates the manifest after configuring, so this has to happen at build time
custom_target(
    'android-permissions',
    output: 'permissions.stamp',
    command: [find_program('add_permissions.py'), root],
    build_by_default: true,
    build_always_stale: true,
)

# Runtime files, packaged into the APK as assets
gschema_conf = configuration_data()
gschema_conf.set('APP_ID', base_id)
gschema_conf.set('APP_IDPATH', app_idpath)
gschema_conf.set('APP_NAME', app_name)
configure_file(
    input: root / 'crates/rnote-ui/data/app.gschema.xml.in',
    output: base_id + '.gschema.xml',
    configuration: gschema_conf,
    install: true,
    install_dir: datadir / 'glib-2.0/schemas',
    install_tag: 'runtime',
)
sounds = run_command(
    'find',
    root / 'crates/rnote-engine/data/sounds/brush',
    root / 'crates/rnote-engine/data/sounds/marker',
    root / 'crates/rnote-engine/data/sounds/typewriter',
    '-name',
    '*.wav',
    check: true,
).stdout().strip().split('\n')
install_data(sounds, install_dir: datadir / app_name / 'sounds', install_tag: 'runtime')
install_subdir(
    root / 'crates/rnote-engine/data/fonts',
    install_dir: datadir / 'fonts' / app_name + '-fonts',
    strip_directory: true,
    install_tag: 'runtime',
)
