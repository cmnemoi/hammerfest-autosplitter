# hammerfest-autosplitter

[![Continuous Integration](https://github.com/cmnemoi/hammerfest-autosplitter/actions/workflows/continuous-integration.yml/badge.svg)](https://github.com/cmnemoi/hammerfest-autosplitter/actions/workflows/continuous-integration.yml)
[![Continuous Delivery](https://github.com/cmnemoi/hammerfest-autosplitter/actions/workflows/continuous-delivery.yml/badge.svg)](https://github.com/cmnemoi/hammerfest-autosplitter/actions/workflows/continuous-delivery.yml)
[![Coverage](https://codecov.io/gh/cmnemoi/hammerfest-autosplitter/graph/badge.svg)](https://codecov.io/gh/cmnemoi/hammerfest-autosplitter)

A LiveSplit autosplitter for [Hammerfest and Eternalfest](https://eternalfest.net).
It starts the timer on level 0, splits on each level and on the final elevator,
and resets after a game over.

## Speedrun

LiveSplit already knows the autosplitter: you have nothing to download.

1. Right click › **Edit Splits**, type `Hammerfest` as **Game Name**, and click **Activate**.
2. Right click › **Compare Against › Game Time**. Skip it and the big timer shows
   real time, which starts a few hundred milliseconds late.

![LiveSplit Splits Editor with the Hammerfest autosplitter](docs/splits-editor.png)

Play in Eternaltwin, in [Eternalfest Desktop](https://github.com/cmnemoi/eternalfest-desktop),
or on eternalfest.net in Firefox with the [Ruffle extension](https://addons.mozilla.org/firefox/addon/ruffle_rs/).
Keep one game open at a time.

On Linux and macOS, LiveSplit runs as LiveSplit One Druid: see
[Run it on Linux](docs/how-to/run-on-linux.md) and [Run it on macOS](docs/how-to/run-on-macos.md).
[Tested setups](docs/tested-setups.md) lists where it ran against a real game.

## Play for points

LiveSplit shows the points of each level, the gap to your best game, and your score.

- **Windows**: download [hammerfest-points.zip](../../releases/latest/download/hammerfest-points.zip)
  and follow its [LISEZ-MOI](src/windows/player/LISEZ-MOI.md), in French.
- **Linux**: see [Play for points](docs/how-to/play-for-points.md).

## Development

Requirements: [mise](https://mise.jdx.dev). Every project command is a mise task (`mise tasks` lists them):

```sh
mise run build       # the autosplitter, in target/wasm32-unknown-unknown/release
mise run test:unit   # the fast tests, about a second
mise run test        # every test, replays of real captures included
mise run check       # lint and static analysis
mise run pack:points # the zip for points on Windows, in target/windows
```

On Windows, the build needs a C++ linker:

```sh
winget install Microsoft.VisualStudio.2022.BuildTools \
  --override "--quiet --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

[asr-debugger](https://github.com/LiveSplit/asr-debugger) reloads the module each
time you build it again:

```sh
tools/asr-debugger.exe target/wasm32-unknown-unknown/release/hammerfest_autosplitter.wasm
```

Commits follow [Conventional Commits](https://www.conventionalcommits.org).
[release-please](https://github.com/googleapis/release-please) keeps a release
pull request open; merging it publishes the release, and LiveSplit downloads it
at the next activation.

- [How it works](docs/index.md): start here.
- [Specs](docs/specs): behaviors carry stable IDs such as `{#points::the-mode-is-a-choice}`,
  referenced from tests and code with `@spec`.

## License

[Apache 2.0](LICENSE). Some reverse-engineering code and artefacts, such as
`vendor/hf.map.json`, come from [Eternalfest](https://gitlab.com/eternalfest), MIT.
