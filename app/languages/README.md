# Language files

The `languages` folder must be next to `Calcolatrice.exe`. It includes `en.json` (English) and `it.json` (Italian), both of which can be edited without rebuilding the application.

In **Settings → Language**, select the system language or a specific language. Your choice is saved in preferences and applied immediately. The system language is used on first launch, including when loading older preferences that do not contain this option.

On Windows, the first preferred interface language is read. The application first looks for the full locale code, then its parent language: for example, `it-IT` and `it-CH` use `it.json` if no specific file exists. If no compatible language is available, English is used.

## Customizing strings

The files use UTF-8 JSON. `name` is the name shown in the selector; `strings` contains the key/value pairs. Edit the values on the right and leave the keys unchanged:

```json
{
  "name": "English",
  "strings": {
    "Settings": "Options",
    "Memory {0}": "Memory slot {0}"
  }
}
```

The strings in `en.json` are customizable too: the English embedded in the application is only the fallback baseline. For each missing entry, the value from `en.json` is used first, followed by the embedded English value. The application works in English even without the `languages` folder.

Keep placeholders such as `{0}` and `{1}`: you may reorder them, but must not remove or rename them. Use `\n` for line breaks. Empty entries or entries with incorrect placeholders are ignored; an invalid JSON file is ignored entirely. Settings displays any problems.

After editing, click **Reload language files** in Settings or restart the application. Formulas, unit symbols, currency codes, and user-entered data retain their meaning regardless of the translated labels.

## Adding a language

Copy `en.json`, use a language code as the filename (for example, `fr.json` or `pt-BR.json`), update `name`, and translate the values. After reloading the files, the new language appears automatically in the selector. Translations can be partial because missing entries fall back to English.

## Running from source

After building, copy this folder next to the generated executable (`target/debug/languages` or `target/release/languages`). The path is always resolved relative to the executable, not the directory from which it is launched. To distribute the application, include `Calcolatrice.exe` and the `languages` folder.
