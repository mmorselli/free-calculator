# Credits

The Rust code and interface were independently rewritten. The numerical conversion tables and mathematical rules are documented in MECHANICS.md.

Open-source dependencies declared in Cargo.toml: eframe/egui (MIT or Apache-2.0), image (MIT or Apache-2.0), serde and serde_json (MIT or Apache-2.0), rust_decimal (MIT), ureq (MIT or Apache-2.0), and winit on macOS (Apache-2.0). Builds must retain the licenses for the resolved dependency versions.

Currency conversion uses the public Frankfurter API, https://frankfurter.dev/. Requests are made only when **Update rates online** is clicked; no private key is used. Reference rates are displayed with their dates and cached locally. Available currencies depend on the provider.

The Segoe UI font is read from the computer's Windows installation; the font file is not redistributed. Navigation and command icons use text or vector drawings implemented in the new code.
