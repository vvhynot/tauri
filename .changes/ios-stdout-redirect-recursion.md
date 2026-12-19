---
"tauri": patch:bug
---

Fix iOS debug builds deadlocking when os_log output is mirrored back to stderr (Xcode console redirection or `OS_ACTIVITY_DT_MODE`), by forwarding captured stdout/stderr to the original descriptors instead of re-logging through os_log.
