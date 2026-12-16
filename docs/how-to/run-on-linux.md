# Run it on Linux

LiveSplit itself is Windows only. On Linux, use
[LiveSplit One Druid](https://github.com/AlexKnauth/livesplit-one-druid), a
desktop build of LiveSplit One. The build tested here is release 0.9.1.

---

## Try the points mode from this repository

1. Open LiveSplit, ready to use:

   ```sh
   mise run livesplit:points
   ```

   It builds the module and downloads LiveSplit the first time. The points
   mode is on, and the columns are there.

2. Start EternalTwin, and play. LiveSplit finds the game by itself, whichever
   of the two you open first.
3. After the game, right-click LiveSplit, then **Splits → Save**. It may ask
   **Update Times?** first. That is about your times only: the points are saved
   whatever you answer.

All of it lives in `~/.local/share/hammerfest-livesplit`, away from any other
LiveSplit One you have. The next start finds your record there. To forget the
record and start again:

```sh
mise run livesplit:points -- --reset
```

After a change of the code, close LiveSplit and run the first command again.

## Set up your own LiveSplit

Right-click the window. Everything is in that menu:

| you want | menu |
| --- | --- |
| to open your splits | **Splits → Open...** |
| to load the autosplitter, a `.wasm` file | **Open Auto-splitter...** |
| to tick **Mode points** | **Edit Auto-splitter Settings...** |
| to add a column | **Layout → Edit...** |
| to race on the clock of the game | **Compare Against → Game Time** |

It remembers one autosplitter for all your splits, and not one for each file.

## When the timer does not start

Read the log first. The command above prints where it is. For your own
LiveSplit, the log is off, and its README says how to turn it on.

| the log | what it means |
| --- | --- |
| no `started` line | the module did not load: check its path |
| `started`, and no `attached` | no game was found, or its memory cannot be read |
| `attached`, and no `game started` | the game is found: start a new one, from its first level |

Linux may forbid a program to read the memory of another. This says so when it
prints anything but `0`:

```sh
cat /proc/sys/kernel/yama/ptrace_scope
```

Then allow LiveSplit alone, once:

```sh
sudo setcap cap_sys_ptrace=ep /path/to/LiveSplitOne
```

Prefer this to `sudo LiveSplitOne`: as `root`, it reads another configuration,
so it opens neither your splits nor your layout.

## When nothing is saved

LiveSplit One asks its questions through `zenity` or `kdialog`. With neither,
it gives up the save and says nothing. Install one of them.

## Check it without a game

```sh
mise run e2e:points
```

A process that looks like Ruffle plays for points in front of the module, in
the runtime of LiveSplit. It ends with `PASS` or `FAIL`.
