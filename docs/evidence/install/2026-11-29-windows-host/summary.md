# Windows v0.2.1 silent host install/removal

Date: 2026-11-29. Maintainer record of the separately authorized host check.

The published Windows x64 installer was 7,791,928 bytes, SHA-256
`61a142318cff555eae0881222bcbbf57cde6fbf34facc53b830709aade81e388`,
PE version 0.2.1, Authenticode Valid with the expected publisher and Microsoft timestamp.

- Windows host build 26300, current user, no elevation. No Lite installation, registration,
  shortcut or running Lite process was present before setup. An existing user-data directory
  was checked for path presence only; its project contents were not read or compared.
- Hidden setup with `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /NOCLOSEAPPLICATIONS`
  returned **exit 0**. It installed version 0.2.1 per-user, with the expected Start Menu
  target and a default desktop shortcut; there was no machine-wide registration.
- The installed app was 22,299,408 bytes, SHA-256
  `fcca311785bd973edddcc975c7e6d2c2759e5e3edf7b96f3722604b0a0e15bf8`,
  Authenticode Valid. The manual, API guide and six offline figures were present;
  no evidence directory shipped.
- The newly registered uninstaller ran hidden with
  `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART` and returned **exit 0**.
  The install directory, current-user registration and both shortcuts were gone afterward.
- The separate pre-existing user-data directory remained present after removal.
  This establishes **folder presence only**, not preservation or equality of project contents.

No application or interactive wizard was launched, no app was force-closed, and legacy
PatentForge was not touched. This is **silent host setup/removal**, not first launch,
upgrade/rollback, interactive application acceptance or a clean Windows guest pass.
The earlier Sandbox attempt was inconclusive and supplies no guest acceptance result.
This documentation pass did not rerun setup or uninstall.
