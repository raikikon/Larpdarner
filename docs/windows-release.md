# Larpdarner Windows x64 update

Download `Larpdarner-v0.1.0-windows-x64-UPDATE.zip` from the
[GitHub release](https://github.com/raikikon/Larpdarner/releases/tag/v0.1.0)
or the repository's [`releases/`](../releases/) directory.

## Install

1. Set up the upstream [larp FULL Windows NVIDIA package](https://github.com/gamingwithhomie/larp/releases)
   and configure it for your own game files.
2. Close the game and back up your existing `Larp/bin/larp.exe`.
3. Extract this ZIP into the folder containing `Larp`, merging the included
   `Larp` directory and replacing `Larp/bin/larp.exe`.
4. Start your usual `series-s.cmd` or `series-x.cmd` launcher.

This is an update package, not a standalone runtime. It contains no game files,
personal configuration, saves, shader caches, or third-party runtime DLLs.
Your existing `controls.ini`, `settings.ini`, `options.ini` and launchers remain
in place. `controls.example.ini` is a reference; do not rename it over your
existing configuration unless you intend to replace your settings.

## Included features

- F10 Real, Generated and Output FPS counters based on runtime presentations.
- F10 → Controls → Key bindings for keyboard, Mouse1–5 and wheel inputs.
- Darner preset that preserves sensitivity and camera options.
- Bindings-only, direct-camera and keyboard-driving options.

See the included controls guide and the repository README for DLSS/Streamline
and MFG Unlocker setup. Frame generation needs the appropriate runtime
libraries and compatible hardware/drivers. Performance varies; 4× generation
is not guaranteed by selecting 4×, and generated FPS is not real rendered FPS.

## Verify the download

Run `Get-FileHash .\Larpdarner-v0.1.0-windows-x64-UPDATE.zip -Algorithm SHA256`
and compare the result with `SHA256SUMS.txt` beside the download.

Source and licenses: [Larpdarner](https://github.com/raikikon/Larpdarner),
based on [larp](https://github.com/gamingwithhomie/larp) with adaptations from
[Darner](https://git.gtahub.st/TrustNo1/Darner). GPL-3.0-or-later;
the license is included in the archive.
