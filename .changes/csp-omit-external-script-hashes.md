---
"tauri": patch:bug
"tauri-codegen": patch:bug
---

Stop adding SHA-256 hashes for bundled external JS/MJS assets to `script-src`, since `'self'` already permits them. Only inline script hashes are added now, keeping the generated CSP header below WebKit's 16 KiB limit.
