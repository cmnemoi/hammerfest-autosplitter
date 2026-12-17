# Tested setups

Where the autosplitter was run against a real game. Linux and macOS need
[LiveSplit One Druid](https://github.com/AlexKnauth/livesplit-one-druid).

| system | game player |
| --- | --- |
| Windows | Eternaltwin 1.0.0 |
| macOS ARM | Eternaltwin 0.6.6 |
| macOS ARM | Eternalfest Desktop 0.5.0, Adobe's Flash projector 32.0.0.465 under Rosetta 2 |
| Linux x64 | Eternaltwin 1.0.0 |
| Linux x64 | Firefox ESR 140, Ruffle extension 0.6.0, on eternalfest.net |
| Linux x64 | [Eternalfest Desktop](https://github.com/cmnemoi/eternalfest-desktop#install) 0.1.0, Ruffle 0.6.0 |
| Linux x64 | Eternalfest Desktop after 0.3.0, Adobe's Flash projector 32.0.0.465 |
| Linux x64 | Adobe's Windows Flash projector 32.0.0.465 under Wine 10.0, as Eternalfest Desktop starts it on Windows |

The points table for LiveSplit for Windows 1.8.37 was checked under Wine only.

When several game players run at once, the autosplitter reads Eternaltwin, then
the Flash projector, then Ruffle, then Firefox, and writes its choice in its log.
