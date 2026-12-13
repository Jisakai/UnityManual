# fully made using ai tools

I directed the project. AI wrote the code, the tests, and this README. The documentation you read in the app comes from Unity.

---

# Offline reader for the Unity Manual

Search the English User Manual and Scripting API in one native Windows app. Keep several Unity versions side by side and switch without restarting. The reader and importer share the same One Dark theme. You don't need the Unity Editor, a browser, or Python to use the download.

**[Download for Windows x64](https://github.com/Jisakai/UnityManual/releases/latest/download/Unity-Manual-Windows-x64.zip)** · [Release notes](https://github.com/Jisakai/UnityManual/releases/latest)

## First launch

1. Extract the whole ZIP into a writable folder. Keep `Unity Manual.exe` and `Import Manual.exe` together. Allow 2 GB of working space for setup.
2. Open `Unity Manual.exe`. If there's no local library, it opens the version picker. `Import Manual.exe` opens the picker directly.
3. Select your version. Choose **Download Unity … docs** to fetch the English archive directly from Unity. For completely offline setup, choose or drop a supported original ZIP, then click **Import ZIP**. If `UnityDocumentation.zip` is beside the app, the picker offers it automatically. Nothing downloads until you click the download button.
4. The reader opens the new manual when indexing and verification finish. Click the version number in the toolbar or **Settings → Versions** to add or open another edition. Reading and search stay offline.

Already have a library from this reader? Keep `Manual-6.5.db` (or the matching versioned file) beside the app. The importer won't replace an existing database. To reimport a version, close the app and move that database to a backup folder first.

## Tested editions

These counts come from imports of the English snapshots listed in [the importer](tools/import_manual.py). They include searchable Manual and Scripting API pages, not empty API stubs.

| Unity | Original ZIP | Pages | Images |
| --- | ---: | ---: | ---: |
| 6.6 | 540 MB | 50,366 | 2,547 |
| 6.5 | 507 MB | 45,582 | 2,551 |
| 6.3 | 474 MB | 38,974 | 2,531 |
| 6.0 | 392 MB | 34,752 | 2,387 |
| 2022.3 LTS | 347 MB | 30,355 | 2,884 |

The importer checks local ZIPs against the SHA-256 values in `SNAPSHOTS`. Unity sometimes updates the archive at the same address. If a local ZIP is unrecognized, use the built-in download or a supported snapshot. Direct downloads use Unity's HTTPS endpoint and check the transfer, language, version and resulting library. Keep the ZIP if you need to set up another machine offline.

## Appearance

The article, sidebar and toolbar each tint the Windows backdrop once. For blur, turn on **Settings → Personalization → Colors → Transparency effects** in Windows and bring the reader into focus. Windows can substitute a solid background when the window is inactive or power saving is on.

## Shortcuts

- **Ctrl+K / Ctrl+F:** search. Choose All, Manual, or Scripting API. Enter opens the first result. Esc returns to the article.
- **Alt+Left / Alt+Right** or mouse side buttons: page history. **Ctrl+B:** sidebar. **Ctrl+D:** add/remove a bookmark. **Ctrl+,** opens reading settings.
- Click the chevron to expand a chapter. Click a figure to enlarge, or Copy on a code block. External web links copy their URL instead of starting a browser. Some web links do not have an offline target.
- The reader saves bookmarks, settings and the 50 most recent pages separately for each version under `%LOCALAPPDATA%\UnityManual` (for example, `reader-65.json`). `edition.txt` stores the last version you opened.

## Content and limitations

This independent reader is not an official Unity product. The GitHub release includes the reader and importer, not Unity's documentation. Documentation and figures © Unity Technologies. See the terms included in your version of the manual, for example [Unity 6.5 terms](https://docs.unity3d.com/6000.5/Documentation/Manual/TermsOfUse.html), including the separate terms for code snippets.

Some articles link to files missing from Unity's archive. The reader keeps available captions, displays GIFs as stills, and resizes large images to limit memory use. In 2022.3, four title-only chapters use their table of contents as a list of links.

## Rebuild on Windows

The checked-in Rust toolchain override uses stable `x86_64-pc-windows-gnullvm`. Put LLVM-MinGW UCRT (including `windres`) on PATH. Use Python 3.11+ with SQLite FTS5 in a clean virtual environment. In Git Bash, with the original English 6.5 archive in the project root:

```sh
python -m pip install lxml==6.2.1 resvg-py==0.5.0 Pillow==13.0.0 pyinstaller==6.22.3
python tools/test_setup.py
python tools/import_manual.py --version 6.5 UnityDocumentation.zip
python tools/test_pack.py dist/Manual-6.5.db
python tools/test_memory.py dist/Manual-6.5.db
cargo test --locked
cargo build --release --locked --target-dir target/public
python -m PyInstaller -y --onefile --windowed --noupx --icon "$(pwd -W)/assets/icon.ico" --name 'Import Manual' --distpath target/release-tools --specpath target/release-tools --workpath target/import-build --hidden-import PIL.AvifImagePlugin --hidden-import PIL.WebPImagePlugin tools/import_manual.py
python tools/release.py
python tools/package.py
python tools/test_release.py
```

`tools/release.py` packages only the reader, importer, README and notices in `target/releases`. Run it in the same Python environment used for PyInstaller. `tools/package.py` makes a personal offline backup with the local database and the same release executable. Do not upload that backup. To run the preview and memory commands below, copy `target/public/release/unity-manual.exe` to `dist/Unity Manual.exe`. Set `UNITY_TEST_LIBRARY` to a folder containing all five databases to run the cross-version Rust test. The Fastframe UI and fonts are pinned to v0.19.0. The packer resolves the profiler user counters diagram from the same archive's matching `.jpg`.

Run `python tools/preview.py 'dist/Unity Manual.exe' previews` to render Windows screenshots. `python tools/ram.py 'dist/Unity Manual.exe' benchmarks/local.json Manual/UnityManual Manual/class-Rigidbody --search=Rigidbody Manual/troubleshooting-direct-indirect-noise Manual/execution-order` measures isolated launches with psutil, not screenshots. It reports private resident RAM, total working set (including shared libraries), committed bytes, and idle CPU separately. Results are samples, not hard limits.
