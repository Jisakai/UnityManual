# Unity Manual Reader

Search the Unity Manual and Scripting API offline on Windows without reopening your browser tabs. When you switch projects, pick the matching Unity version from the toolbar.

**[Download for Windows x64 (ZIP)](https://github.com/Jisakai/UnityManual/releases/latest/download/Unity-Manual-Windows-x64.zip)** · [Release notes](https://github.com/Jisakai/UnityManual/releases/latest) · [Memory usage](#memory-usage) · [Report an issue](https://github.com/Jisakai/UnityManual/issues)

![The full Unity 6.5 reader window: Ctrl+K focuses search, typing Rigidbody finds the class, and Enter opens its API page. The page scrolls to Properties.](assets/demo.gif)

[Watch the MP4](assets/demo.mp4) · [Search results](docs/search.png) · [API article](docs/article.png)

## Quick start

The ZIP contains the native reader and importer. You don't need the Unity Editor or Python. Unity's English documentation is a separate download for each [supported version](#supported-unity-versions).

1. Extract the entire ZIP to a writable folder. Keep both executables together and allow **2 GB of free space** for setup.
2. Open `Unity Manual.exe` and select the Unity version your project uses.
3. Click **Download Unity … docs** to get the files directly from Unity. For offline setup, drop a supported `UnityDocumentation.zip` into the window and click **Import ZIP** instead.

The manual opens when indexing and verification finish. You can now read and search offline. Click the version number in the toolbar to add or switch versions without restarting.

## Supported Unity versions

| Unity | English ZIP | Searchable pages | Images |
| --- | ---: | ---: | ---: |
| 6.7 | 596 MB | 54,964 | 2,614 |
| 6.6 | 540 MB | 50,366 | 2,547 |
| 6.5 | 507 MB | 45,582 | 2,551 |
| 6.3 | 474 MB | 38,974 | 2,531 |
| 6.0 | 392 MB | 34,752 | 2,387 |
| 2022.3 LTS | 347 MB | 30,355 | 2,884 |

Counts include Manual and Scripting API pages from the [tested English archives](tools/import_manual.py), excluding empty API entries. Unity sometimes updates these archives, so the numbers can change.

<details>
<summary><strong>Importing a ZIP, updating the reader, and moving your library</strong></summary>

Open `Import Manual.exe` or go to **Settings → Versions**. Use **Choose ZIP…** to select an archive, or put `UnityDocumentation.zip` beside the app and the importer will find it automatically. Nothing downloads until you click the download button.

The importer checks local ZIPs against the SHA-256 hashes in `SNAPSHOTS`. If it doesn't recognize your archive, use the built-in download or a matching snapshot. For direct downloads, the importer checks the transfer, language, version, and resulting library.

Each version has its own database, such as `Manual-6.5.db`. Keep these files beside the executables when moving or updating the reader. The importer won't overwrite a database. To reimport a version, close the reader and move that file to a backup folder first.

</details>

## Search and navigation

Press `Ctrl+K` and type `Rigidbody`. Choose **Manual** for the physics guide, **Scripting API** for the class reference, or **All** to see both.

To browse by chapter, click the arrow beside a chapter in the sidebar. Click a figure to enlarge it or use **Copy** on a code example.

| Action | Shortcut |
| --- | --- |
| Focus search | `Ctrl+K` or `Ctrl+F` |
| Open the first result | `Enter` |
| Return to the article | `Esc` |
| Go back or forward | `Alt+←` / `Alt+→` or mouse side buttons |
| Toggle the sidebar | `Ctrl+B` |
| Add or remove a bookmark | `Ctrl+D` |
| Adjust text size and reading width | `Ctrl+,` |

<details>
<summary><strong>Bookmarks, history, and appearance</strong></summary>

Each Unity version has its own bookmarks, reading settings, and list of 50 recent pages. The reader saves them in `%LOCALAPPDATA%\UnityManual` (for example, `reader-65.json`). The file `edition.txt` records the last version you opened.

The reader and importer use the One Dark theme. For background blur, enable **Settings → Personalization → Colors → Transparency effects** in Windows. Windows may use a solid background when the window is inactive or power saving is on.

</details>

## Memory usage

The reader used **47–62 MiB of private RAM** across five launches on one Windows 11 PC. Including shared memory, the total working set was **107–128 MiB**. These are measurements, not limits.

![Private RAM by view: Manual home 62.2 MiB, Rigidbody component 47.2 MiB, Rigidbody search 60.8 MiB, lighting noise guide 54.1 MiB, and event execution order 60.2 MiB.](docs/ram.png)

<details>
<summary><strong>How memory was measured</strong></summary>

The [test script](tools/ram.py) launched [reader v0.1.0](https://github.com/Jisakai/UnityManual/releases/tag/v0.1.0) separately for each view of the Unity 6.5 library. It waited two seconds after the window appeared, then took ten samples at 160 ms intervals. Each bar shows the median private working set. The [CSV](docs/ram-samples.csv) also lists the total working set from the last sample of each run.

</details>

## Offline limitations

External links copy their URL to the clipboard rather than opening a browser. Some figures are missing from Unity's archives. The reader keeps available captions, displays animated GIFs as still images, and resizes large images to reduce memory use. In Unity 2022.3, four chapters have no body text, so the reader lists their child pages instead.

## Build from source

The reader uses Rust, Fastframe, and SQLite. The Python importer builds a searchable local database from Unity's English documentation archive.

<details>
<summary><strong>Windows build, tests, and packaging</strong></summary>

The repository pins Fastframe to v0.19.0 and selects the stable `x86_64-pc-windows-gnullvm` Rust toolchain. Put LLVM-MinGW UCRT (including `windres`) on `PATH`. Activate a clean Python 3.11+ virtual environment with SQLite FTS5 support.

Run these commands in Git Bash from the repository root with the supported English Unity 6.5 `UnityDocumentation.zip` in place. To test version switching, set `UNITY_TEST_LIBRARY` to a folder containing a database for each supported version before running `cargo test`.

```sh
python -m pip install lxml==6.2.1 resvg-py==0.5.0 Pillow==13.0.0 pyinstaller==6.22.3
python tools/test_setup.py
python tools/import_manual.py --version 6.5 UnityDocumentation.zip
python tools/test_pack.py dist/Manual-6.5.db
python tools/test_memory.py dist/Manual-6.5.db
cargo test --locked
cargo build --release --locked --target-dir target/public
```

Build the importer and package the Windows ZIP in the same Python environment:

```sh
python -m PyInstaller -y --onefile --windowed --noupx \
  --icon "$(pwd -W)/assets/icon.ico" --name 'Import Manual' \
  --distpath target/release-tools --specpath target/release-tools \
  --workpath target/import-build --hidden-import PIL.AvifImagePlugin \
  --hidden-import PIL.WebPImagePlugin tools/import_manual.py
python tools/release.py
```

The public ZIP in `target/releases` contains the reader, importer, README, [license](LICENSE), and notices. To test both package formats, also build the personal backup. **Do not publish the personal backup:** it includes the Unity documentation database.

```sh
python tools/package.py
python tools/test_release.py
```

To capture previews or measure memory, copy `target/public/release/unity-manual.exe` to `dist/Unity Manual.exe` beside `Manual-6.5.db`. The memory test launches the reader separately for each page without capturing screenshots. It reports private RAM, total working set, committed memory, and idle CPU separately.

```sh
python -m pip install psutil
python tools/preview.py 'dist/Unity Manual.exe' previews
python tools/ram.py 'dist/Unity Manual.exe' benchmarks/local.json \
  Manual/UnityManual Manual/class-Rigidbody --search=Rigidbody \
  Manual/troubleshooting-direct-indirect-noise Manual/execution-order
```

To rebuild the demo, use a 100% display scale and put `ffmpeg` and `ffprobe` on `PATH`. The recorder uses the native preview for stills and an opt-in `record-demo` build for keyboard input and scrolling. It captures only the reader, then adds a moving background behind its transparent panes. The background is part of the video, not a reader setting.

```sh
python -m pip install numpy scipy Pillow
python tools/record_demo.py
python tools/test_demo.py
```

</details>

## Attribution

Unity Manual Reader is an independent project, not an official Unity product. Documentation and figures © Unity Technologies. Check the documentation terms for your edition, including the separate terms for code snippets. See [Unity 6.5 terms of use](https://docs.unity3d.com/6000.5/Documentation/Manual/TermsOfUse.html).

## AI disclosure

I directed the project. AI tools generated all code and tests for the reader and importer, as well as this README. Unity provides the Manual and Scripting API content.
