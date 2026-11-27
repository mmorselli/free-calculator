# Free Calculator

A portable desktop calculator for Windows, written in Rust with egui. Six calculation modes, clean light and dark themes, editable translations, and local history in one standalone application.

| Dark theme | Light theme |
| --- | --- |
| ![Free Calculator in dark mode](checks/i18n/screenshot.png) | ![Free Calculator in light mode](checks/i18n/basic-light.png) |

## Features

- **Standard:** decimal arithmetic, percentages, parentheses, keyboard input, and configurable operator precedence.
- **Scientific:** trigonometry, degrees/radians/gradians, powers, roots, logarithms, factorials, and 126 constants.
- **Programmer:** 64-bit integers, binary/octal/decimal/hexadecimal bases, bitwise operations, rotations, shifts, and a bit/ASCII panel.
- **Financial:** tax, markup, discount, investments, annuities, loans, net present value, and internal rate of return.
- **Unit conversion:** 340 units across 26 categories, with search and favorite conversions.
- **Currency conversion:** manual rates or on-demand updates from Frankfurter, with a local cache and rate dates.

The application also includes multiple memory slots, descriptive statistics, persistent history, a compact layout, and light, dark, or system appearance.

## Run on Windows

Download the repository using **Code → Download ZIP**, extract it, and open [`app/Calcolatrice.exe`](app/Calcolatrice.exe). Alternatively:

```powershell
git clone https://github.com/mmorselli/free-calculator.git
cd free-calculator
.\app\Calcolatrice.exe
```

The included executable targets **Windows x64** and requires no Microsoft Store, .NET, or Rust installation. It is the verified development build; an optimized release build can be compiled from source using the instructions below.

To move the application elsewhere, copy `Calcolatrice.exe` and the entire `languages` folder together. Use a writable folder: history, memory, preferences, favorites, and cached rates are stored in `calcolatrice-dati.json` beside the executable. This personal data file is excluded from Git.

No network request is made at startup. Currency rates are fetched only when you choose **Update rates online**.

## Languages and customization

Open **Settings → Language** to select **System language**, **English**, or **Italiano**. Changes apply immediately and the choice is saved.

- The initial setting follows the operating system's preferred interface language.
- Regional variants use their parent language when needed: for example, `it-IT` uses `it.json`.
- If no compatible language file is available, the application uses English.
- Both [`en.json`](app/languages/en.json) and [`it.json`](app/languages/it.json) are editable, including the base English strings.
- Missing translations fall back to the external English catalog, then to the English catalog embedded in the executable.

Language files are UTF-8 JSON objects. Keep the keys unchanged and edit the values:

```json
{
  "name": "English",
  "strings": {
    "Settings": "Options",
    "Memory {0}": "Memory slot {0}"
  }
}
```

Preserve placeholders such as `{0}` and `{1}`; their order may be changed. Select **Reload language files** after editing, or restart the application. Invalid files or entries are skipped and reported in Settings.

To add a language, copy `en.json`, rename it to a language code such as `fr.json` or `pt-BR.json`, update `name`, and translate the values. The file appears automatically in the language selector after reloading. Partial translations are supported.

Language files are always read from the `languages` directory beside the running executable, independently of the current working directory. This setting controls interface text; number-format options remain separate.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Enter | Calculate |
| Esc | Clear |
| Backspace | Delete a digit |
| Ctrl+C | Copy |
| Ctrl+V | Paste |

Enter expressions directly, for example `(2+3)*4`, `sin(30)`, `ncr(5;2)`, or `200+10%`. Both a dot and a comma are accepted as decimal separators. Semicolons separate function arguments.

## Build from source

Windows builds require stable Rust with the MSVC toolchain, Visual Studio C++ Build Tools, and the Windows SDK. Run Cargo commands from `app` so its local Cargo configuration is applied.

```powershell
cd app
cargo build --locked
cargo test --locked
Copy-Item -LiteralPath .\languages -Destination .\target\debug\ -Recurse -Force
.\target\debug\calcolatrice.exe
```

For an optimized build:

```powershell
cargo build --release --locked
Copy-Item -LiteralPath .\languages -Destination .\target\release\ -Recurse -Force
.\target\release\calcolatrice.exe
```

Distribute the resulting executable together with its `languages` folder. Windows icons are embedded at build time, and the MSVC x64 configuration links the C runtime statically. Windows is the verified target platform.

## Verification

The current build passed **21 Rust tests** and **46 application checks**. The display test checks that long results fit at several window widths and display scales. The language tests cover system selection, regional fallback, English customization, missing or malformed files, placeholders, reloading, and compatibility with existing preferences.

The application can generate screenshots and run its built-in checks with an isolated state:

```powershell
# Run from the repository root
.\app\Calcolatrice.exe --screenshot .\checks\i18n\screenshot.png
```

This produces 34 screenshots covering both languages and themes, all modes, compact layouts, sample history, and language settings. It also writes `screenshot.checks.json`, then exits. It neither reads nor changes personal calculator data and makes no network requests.

The UI checks use egui pointer and keyboard events; they do not exercise native Windows input. Live currency updates and an optimized release build were not part of this verification. See the [test notes](app/TESTING.md), [check results](checks/i18n/screenshot.checks.json), and [build metadata](app/build-info.json) for details.

## Project layout

```text
app/
  src/              Application, calculation engine, UI, themes, and localization
  assets/           Embedded application icons
  languages/        Editable English and Italian catalogs
  Cargo.toml        Rust package and dependencies
  Cargo.lock        Locked dependency versions
  Calcolatrice.exe  Verified portable Windows build
checks/             Retained verification reports and screenshots
reference/newstyle/ Light and dark design references
```

Further documentation: [application guide](app/README.md), [language file guide](app/languages/README.md), [calculation notes](app/MECHANICS.md), and [credits](app/CREDITS.md).
