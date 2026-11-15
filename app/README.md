# Standalone Calculator

Double-click **Calcolatrice.exe** to launch it. This is a standalone Windows x64 application: no Microsoft Store, .NET, or Rust installation is required.

The interface was updated using the designs in `reference/newstyle/dark` and `reference/newstyle/light`. Both themes feature separate rounded keys, numbers on neutral surfaces, blue commands, orange operators, and history cards. The sun/moon button in the top bar switches themes; Settings also offers a system theme option.

The side menu provides access to all six modes. In the compact window, the clock button opens history. The expanded menu overlays the content to leave room for the keypad.

## Features

- Standard: decimal arithmetic, percentages, parentheses, keyboard input, copy/paste, and configurable operator precedence.
- Scientific: trigonometry, DEG/RAD/GRAD, powers, roots, logarithms, factorials, and 126 constants.
- Programmer: 64-bit integers, DEC/HEX/OCT/BIN, bitwise logic, rotations, shifts, and a bit/ASCII panel.
- Financial: tax, markup, discount, investments, annuities, loans, NPV, and IRR.
- Conversions: 340 units across 26 categories, search, and favorites.
- Currencies: manual rates or on-demand Frankfurter updates, with a cache and rate dates.
- Multiple memory slots, statistics, history, and local preferences.

Data is saved in `calcolatrice-dati.json` beside the application, so use a writable folder. No network requests are made at startup. Enter calculates, Esc clears, and Backspace deletes a digit; Ctrl+C and Ctrl+V copy and paste. The memory button opens the memory commands.

## Languages

In **Settings → Language**, choose **System language**, **English**, or **Italiano**. Your choice is applied immediately and saved. The default follows the system language; if no compatible translation is available, English is used.

Strings are stored in `languages/en.json` and `languages/it.json`. English can also be customized; use **Reload language files** to apply changes. Missing entries fall back to English, and a backup English catalog is embedded in the executable. Distribute the `languages` folder with the application. See [languages/README.md](languages/README.md) for the file format and instructions for adding languages.

## Update verification — November 15, 2026

The build succeeded, with 20 Rust tests and 44 executable checks passing. The tests also cover the system language, regional variants, saved selections, missing or invalid files, and English customization. The executable checks include 9 interaction checks using pointer and keyboard events routed through egui.

The 34 actual screenshots in `../checks/i18n/` cover every mode in both themes and languages, the minimum window size, history with test data, and language options. Native desktop control was unavailable, so Windows-level clicks were not tested. See TESTING.md for details.

The supplied executable is the verified development build, compiled with `cargo build --locked --offline`. An optimized release build was not performed.

## Rebuilding

To modify and build the source, you need stable Rust, the MSVC toolchain, and the Windows SDK:

```powershell
cargo build --locked
cargo test --locked
cargo build --release --locked
```

The MSVC x64 configuration links the C runtime statically. Icons are embedded: `assets/icon.ico` for Windows and `assets/icon.png` for the application window. They do not need to be distributed separately.

To capture all screenshots and rerun the 44 checks:

```powershell
.\Calcolatrice.exe --screenshot ..\checks\i18n\screenshot.png
```

Screenshot mode uses an isolated state: it neither reads nor modifies personal data, does not connect to the Internet, saves images and a report, then exits. Sample calculations appear only in the history verification screenshots.
