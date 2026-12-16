# Run the Windows programs on Linux

Test the autosplitter with EternalTwin and LiveSplit for Windows, under Wine,
with no Windows machine.

You need [distrobox](https://distrobox.it) with podman or docker, and about
5 GB on the disk of your home.

---

## Install

```sh
mise run wine:setup
```

It creates the `hammerfest-wine` box that `distrobox.ini` describes, then
installs EternalTwin 1.0.0 and LiveSplit 1.8.37 in
`~/.local/share/hammerfest-wine`. Set `HAMMERFEST_WINE_HOME` to install them
elsewhere, on a Linux filesystem.

After a change of `distrobox.ini`, run `distrobox rm --force hammerfest-wine`
first, then the same command: the box is created again, and the programs stay.

## Use

In two terminals:

```sh
mise run wine:etwin
mise run wine:livesplit   # builds the module first, and loads that build
```

Then start a game. The log of the module is in
`~/.local/share/hammerfest-wine/livesplit/livesplit.log`. Once the plugin runs,
it must hold this line:

```
Hammerfest: the Flash plugin of EternalTwin attached
```

`mise run wine:stop` stops both programs.

## What it proves, and what it does not

The module sees what it sees on Windows: the Windows names of the processes,
`pepflashplayer.dll`, and the memory through the Windows API.

Wine is not Windows, however. It maps the modules and lays out the memory in
its own way, and its speed is not the one of Windows. Do not measure a start
there, and check a release on a real Windows when you can.

## Known problem

Seen on 2026-12-16: signing in to Eternalfest fails in EternalTwin under Wine.
The cause is not known yet. So no game was played there, and the module was
only seen to find the plugin. Until this is solved, test with EternalTwin for
Linux.
