# Verification — November 15, 2026

## Language support

- Build: `cargo build --locked --offline`, successful with no warnings.
- Rust tests: `cargo test --locked --offline`, 20 passed. The 10 localization tests cover system and manual selection, regional variants, English fallback, `en.json` customization, invalid files, placeholders, reloading, UTF-8 with a BOM, catalog coverage, and compatibility with older preferences.
- English and Italian catalogs: 805 entries each, covering the interface, help, errors, finance, unit names, and constants. Both catalogs have the same keys and compatible placeholders.
- Executable checks: 44 passed, no failures. Report: `../checks/i18n/screenshot.checks.json`.
- Actual captures: 34 images in `../checks/i18n/`, covering all modes in English and Italian with both themes, compact layouts, history, and the language selector. The main screens, finance, units, and Settings were visually inspected.
- Verification mode uses an isolated state; the personal `calcolatrice-dati.json` file remained unchanged.
- Distributed executable: a copy of the verified development build; its hash is in `build-info.json`. A release build was not performed.

Language detection uses Windows APIs. Selection and fallback cases are tested with language codes supplied to the tests; the operating system's language was not changed. The limitations of native input and online exchange-rate verification described below still apply.

## New light and dark styles

- Build: `cargo build --locked --offline`, successful with no warnings.
- Rust tests: `cargo test --locked --offline`, 10 tests passed.
- Executable checks: 44 passed, no failures. The previous 35 checks were extended with 9 interface checks using egui events: clicking 7 + 3 =, recalling history, switching from dark to light and back, navigating to Scientific and back, keyboard calculations, the compact keypad, and opening the compact menu.
- Actual images in `../checks/newstyle/`: six modes in both themes, Standard at 460 × 600 logical points, and history with sample data. Total: 16 application captures. The report is `screenshot.checks.json`.
- Fixed control spacing in both themes, the last row of the Programmer keypad, and access to constants/memory when the side panel is hidden.
- `Calcolatrice.exe` is a copy of the verified development build; its hash is in `build-info.json`. A release build was not performed.

Desktop control returned “Computer Use native pipe is unavailable”. Interactions are checked through egui's event system rather than native Windows input. Online exchange rates, full equivalence with the original application, and saving/reopening across processes remain outside the verification scope. Personal state was neither used nor modified by these checks.

The 97% comparison recorded in the history below refers to the previous interface and reference image; it does not apply to the new style.

# History — November 14, 2026

## Completed

- Rust build through rebuild_check: successful; the Windows x64 executable launched.
- Actual captures of all six modes: Standard, Scientific, Programmer, Financial, Units, and Currency; images inspected. Fixed the display obscuring the keys, adjusted keypad rows, and replaced missing icons.
- Direct comparison of the original reference/picture-1.png with the updated Standard screen: approximately 97% with rebuild_check; pixel comparison over the shared area: layout 98.45%, detail 95.02%. Evidence ev_f4f7a13c133d2140de99ad8686f1bb8c5e106643b0fdc051d80827628823cca7. The reference contains personal history; the application starts with empty history.
- All 35 checks in the compiled executable, activated by --screenshot, passed. They cover keypad actions, changing the sign while typing, continuing after equals, entering a new digit after equals, CE, memory, decimal precision, integers beyond 2^53, 64-bit overflow, integer negation/squaring, precedence, parentheses, percentages, sin(30), combinations, invalid input, Celsius/Fahrenheit conversion, a zero-interest loan, future value, IRR, and data serialization.
- PE imports verified: Windows/OpenGL system libraries, no CLR/.NET directory, and no dependency on a redistributable VC runtime.
- Data tables: 340 units in 26 groups and 126 constants; the earlier static verification is retained in verification.json.

## Limitations

These checks exercise application actions and the engine, but do not automate mouse clicks or demonstrate full equivalence with the original. Edge cases involving Gamma, nonlinear finance, and sequences of percentages still require comparison. Online exchange rates and saving/reopening across processes were not tested. The rebuild_check mechanics check remains explicitly incomplete.

The initial verification used the available integrated build process. After the icon update, a direct build with `cargo build --locked` succeeded. `cargo test` and `cargo build --release` were not run. Calcolatrice.exe is a byte-for-byte copy of the development build that was actually verified.

The updated images and report are in shots/. These are actual screenshots, not simulated images.

## Icon update

On November 14, 2026, the supplied `reference/icon.ico` (Windows executable resource) and `reference/icon.png` (window icon) were embedded. The copies in `assets/` are identical to the originals. The icon extracted from `Calcolatrice.exe` matches the supplied ICO: 32 × 32 pixels, with no differing pixels. Startup and all 35 checks passed in the rebuilt executable; images and the report from this verification are in `../checks/icon-update/`. The new executable's hash and size are in `build-info.json`.
