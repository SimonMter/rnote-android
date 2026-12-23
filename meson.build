project('rnote', 'c', version: '0.15.0', meson_version: '>= 1.11')

if host_machine.system() != 'android'
    error('This repository only builds the Android app, see README.md')
endif

app_name = 'rnote'
app_name_capitalized = 'Rnote'
base_id = 'com.github.flxzt.' + app_name
app_website = 'https://rnote.flxzt.net'
app_repo_url = 'https://github.com/SimonMter/rnote-android'
app_issues_url = 'https://github.com/SimonMter/rnote-android/issues'
app_support_url = 'https://github.com/SimonMter/rnote-android/issues'
app_donate_url = 'https://rnote.flxzt.net/#support'
app_author_name = 'Felix Zwettler'
app_authors = run_command(
    'cat',
    meson.project_source_root() / 'AUTHORS',
    check: true,
).stdout().strip()
version = meson.project_version()
app_idpath = '/com/github/flxzt/' + app_name + '/'

subdir('build-aux/android')
