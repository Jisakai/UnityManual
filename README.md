# Unity Manual Reader

Search the Unity Manual and Scripting API offline on Windows without reopening your browser tabs. When you switch projects, pick the matching Unity version from the toolbar.

**[Download for Windows x64 (ZIP)](https://github.com/Jisakai/UnityManual/releases/latest/download/Unity-Manual-Windows-x64.zip)** · [Release notes](https://github.com/Jisakai/UnityManual/releases/latest) · [Memory usage](#memory-usage) · [Report an issue](https://github.com/Jisakai/UnityManual/issues)

![A search for Rigidbody in Unity 6.3 shows the API class alongside the Rigidbody physics and Rigidbody 2D manual pages.](docs/search.png)

## Quick start

The ZIP contains the native reader and importer. You don't need the Unity Editor or Python. Unity's English documentation is a separate download for each [supported version](#supported-unity-versions).

1. Extract the entire ZIP to a writable folder. Keep both executables together and allow **2 GB of free space** for setup.
2. Open `Unity Manual.exe` and select the Unity version your project uses.
3. Click **Download Unity … docs** to get the files directly from Unity. For offline setup, drop a supported `UnityDocumentation.zip` into the window and click **Import ZIP** instead.

The manual opens when indexing and verification finish. You can now read and search offline. Click the version number in the toolbar to add or switch versions without restarting.

## Supported Unity versions

| Unity | English ZIP | Searchable pages | Images |
| --- | ---: | ---: | ---: |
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

The reader used **47–62 MiB of private RAM** across five launches on one Windows 11 PC. In a separate comparison with just the Unity 6.5 article *Event function execution order* open, the reader used **59 MiB** and Edge used **178 MiB**.

Opening a browser for one lookup can also bring back your previous tabs. The chart shows **total private RAM for each session**, not the cost of adding a tab to a browser that's already running.

![Private RAM in MiB: reader 59 and Edge 178 with the article alone. With 3 or 15 other documentation tabs restored, Edge used 263 or 331; Firefox used 518 with 15. Edge used 325 with 15 mixed tabs restored and 832 with those tabs opened together.](docs/ram.png)

<details>
<summary><strong>Test conditions and raw measurements</strong></summary>

The chart compares [reader v0.1.0](https://github.com/Jisakai/UnityManual/releases/tag/v0.1.0), Edge 159, and Firefox 162. Each opened the same local article, either from the reader's index or from Unity's original HTML. The browsers used separate test profiles.

- **Documentation tabs:** Local Unity, Git, and Rust pages. The browser restored the saved tabs and opened the Unity article in a new tab.
- **Mixed tabs:** Five local documentation pages and ten websites, including YouTube and Instagram. The browser was signed out. Restoring a session can leave background tabs unloaded, so the last test opened all 15 addresses alongside the article at launch. This was not a video playback test.

Each bar is the median of 11 samples from one launch. Each sample sums private resident memory (USS) across the app and its child processes, excluding shared memory. Sampling began after 8 seconds, or 24 seconds for the last row to allow more time for the sites to load. [View the samples in bytes (CSV)](docs/ram-samples.csv).

The [reader-only test](tools/ram.py) measured the home page, search results, and three articles in separate launches. Including shared memory, the total working set ranged from 107 to 128 MiB. These are measurements, not memory limits.

</details>

## Offline limitations

External links copy their URL to the clipboard rather than opening a browser. Some figures are missing from Unity's archives. The reader keeps available captions, displays animated GIFs as still images, and resizes large images to reduce memory use. In Unity 2022.3, four chapters have no body text, so the reader lists their child pages instead.

## Build from source

The reader uses Rust, Fastframe, and SQLite. The Python importer builds a searchable local database from Unity's English documentation archive.

<details>
<summary><strong>Windows build, tests, and packaging</strong></summary>

The repository pins Fastframe to v0.19.0 and selects the stable `x86_64-pc-windows-gnullvm` Rust toolchain. Put LLVM-MinGW UCRT (including `windres`) on `PATH`. Activate a clean Python 3.11+ virtual environment with SQLite FTS5 support.

Run these commands in Git Bash from the repository root with the supported English Unity 6.5 `UnityDocumentation.zip` in place. To test version switching, set `UNITY_TEST_LIBRARY` to a folder containing all five databases before running `cargo test`.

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

The public ZIP in `target/releases` contains the reader, importer, README, and notices. To test both package formats, also build the personal backup. **Do not publish the personal backup:** it includes the Unity documentation database.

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

</details>

## Attribution

Unity Manual Reader is an independent project, not an official Unity product. Documentation and figures © Unity Technologies. Check the documentation terms for your edition, including the separate terms for code snippets. See [Unity 6.5 terms of use](https://docs.unity3d.com/6000.5/Documentation/Manual/TermsOfUse.html).

## AI disclosure

I directed the project. AI tools generated all code and tests for the reader and importer, as well as this README. Unity provides the Manual and Scripting API content.
