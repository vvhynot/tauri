---
'tauri-cli': 'patch:sec'
---

On Windows, verify the `beforeDevCommand` process still matches the process we spawned and only terminate descendants created after their parent, preventing a reused PID from killing unrelated processes such as system services.
