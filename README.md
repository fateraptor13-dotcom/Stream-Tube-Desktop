<p align="center">
  <img src="assets/logo.png" alt="Method Tube" width="120">
</p>

<h1 align="center">Method Tube</h1>

<p align="center">A native YouTube client for Windows. No browser, no ads.</p>

**[Download for Windows 10/11](https://github.com/fateraptor13-dotcom/Stream-Tube-Desktop/releases/latest)**

Method Tube is a modified version of [Stream Tube](https://github.com/Avaneesh-Inamdar/Stream-Tube-Desktop)
by Avaneesh Inamdar and its contributors, who wrote nearly all of it. It is a separate, unofficial project:
please don't report its problems to them. It isn't affiliated with Google or YouTube.

## What's different from Stream Tube

- Description, comments and videos as tabs beside the player that scroll on their own, so the video stays in view. It opens on the comments (*Settings → Player → Tabs beside the player*, needs a wide window)
- An optional rainbow seek bar (*Settings → Player → Rainbow seek bar*)
- A light / dark switch in the player's right-click menu, under *More options*
- The speed button is on by default

Everything else works as in Stream Tube; its [README](https://github.com/Avaneesh-Inamdar/Stream-Tube-Desktop#readme)
lists all the features. The code still uses the name `streamtube` for the program file, the
`streamtube://` links and the settings folder (`%APPDATA%\StreamTube`), so Method Tube takes the place of an
installed Stream Tube and keeps its settings and history.

## Building

Install [Rust](https://rustup.rs) 1.92 or newer and put `libmpv-2.dll` from
[shinchiro's mpv builds](https://github.com/shinchiro/mpv-winbuild-cmake/releases) in `third_party/mpv/`, then
run `cargo build --release`. The [Windows workflow](.github/workflows/windows.yml) builds the installer.

## Credits

[Stream Tube](https://github.com/Avaneesh-Inamdar/Stream-Tube-Desktop) and its
[contributors](https://github.com/Avaneesh-Inamdar/Stream-Tube-Desktop/graphs/contributors),
[mpv](https://mpv.io), [yt-dlp](https://github.com/yt-dlp/yt-dlp),
[SponsorBlock](https://sponsor.ajay.app), [DeArrow](https://dearrow.ajay.app),
[Return YouTube Dislike](https://returnyoutubedislike.com),
[YouTube Improvements](https://greasyfork.org/scripts/605037) by NovaByte (MIT; the side tabs and rainbow seek bar follow it),
[GPUI](https://www.gpui.rs), [FFmpeg](https://ffmpeg.org) and the annotation archive saved by
[Archive Team](https://wiki.archiveteam.org/index.php/YouTube/Annotations).

## License

[MIT](LICENSE)
