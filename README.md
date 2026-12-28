# Beep Boop

Beep Boop makes your computer sound like a computer from a 1960s movie. It plays
short tones at random pitches, driven by how busy the CPU is: silent when the
machine is quiet, then more beeps as the load rises, and faster ones when it is
working hard.

![The Beep Boop window, with a row of amber lamps showing the CPU load](docs/window.png)

It runs on macOS, Windows and Linux. The Windows and Linux versions are new and
have had little testing.

## Windows

Download `beepboop.exe` from the
[latest release](https://github.com/tangybbq/beepboop/releases/latest) and run
it. There is nothing to install.

The program is not signed, so Windows may say that it protected your PC. To run
it anyway, choose **More info**, then **Run anyway**.

## macOS

You need a recent stable [Rust](https://rustup.rs/). Build the app, and open it
like any other:

```sh
mac/bundle.sh
cp -R "target/Beep Boop.app" /Applications/
```

The app is signed only for the machine that builds it.

If your sound output also has inputs, as a combined device might, macOS may ask
to let Beep Boop use the microphone. It never records anything, so you can
refuse.

## Linux

You need a recent stable [Rust](https://rustup.rs/) and the ALSA development
files: `libasound2-dev` on Debian and Ubuntu, `alsa-lib-devel` on Fedora,
`alsa-lib` on Arch, and `media-libs/alsa-lib` on Gentoo. Then build and install
it for yourself, with an entry in your desktop's app menu:

```sh
linux/install.sh
```

This puts it in `~/.local`. Give another directory to put it there instead.

It works under both X11 and Wayland, and plays through PipeWire or PulseAudio,
or straight through ALSA where neither is running.

## Running from source

```sh
cargo run --release
```

On a Mac, the window has no Dock icon when run this way. macOS treats it as part
of the terminal, and quitting such an icon can kill everything else running
there.

## The window

The lamps show the CPU load across all cores, and the tick below them marks
where the sound begins. An idle desktop still uses some CPU, so if yours beeps
when nothing is happening, raise **Silent at or below** to just above the load
it shows at rest. The settings are remembered.

## Command line

```
beepboop [SECONDS] [--terminal] [--load PERCENT]
```

- `SECONDS` plays for that long, without the window.
- `--terminal` plays without the window until Ctrl-C. On Windows this opens a
  console of its own.
- `--load PERCENT` sounds as if the CPU were that busy, from 0 to 100, instead
  of measuring it.

With cargo, put these after `--`, as in `cargo run --release -- 10 --load 80`.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or
  <http://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
