🌐 **English** · [Polski](Instalacja) · [简体中文](Installation-ZH) · [한국어](Installation-KO)

# Installation

Every release on the [Releases page](https://github.com/michalsarna/baseCreator/releases) holds ready-made packages and archives for each system, plus `SHA256SUMS.txt` to verify the downloads (`sha256sum -c SHA256SUMS.txt`).

| System | Installer / package | Archive |
|---|---|---|
| Windows 10/11 (64-bit) | `basecreator-vX.Y.Z-windows-x86_64-setup.exe` | `basecreator-vX.Y.Z-windows-x86_64.zip` |
| macOS, Apple silicon (M1 and later) | `basecreator-vX.Y.Z-macos-arm64.dmg` | – |
| macOS, Intel | `basecreator-vX.Y.Z-macos-x86_64.dmg` | – |
| Debian / Ubuntu and derivatives, x86_64 | `basecreator-vX.Y.Z-linux-amd64.deb` | `basecreator-vX.Y.Z-linux-x86_64.tar.gz` |
| Debian / Ubuntu and derivatives, ARM64 | `basecreator-vX.Y.Z-linux-arm64.deb` | `basecreator-vX.Y.Z-linux-arm64.tar.gz` |
| Fedora, openSUSE, x86_64 | `basecreator-vX.Y.Z-linux-x86_64.rpm` | `basecreator-vX.Y.Z-linux-x86_64.tar.gz` |
| Fedora, openSUSE, ARM64 | `basecreator-vX.Y.Z-linux-aarch64.rpm` | `basecreator-vX.Y.Z-linux-arm64.tar.gz` |
| Other Linux | – | the `.tar.gz` above |
| FreeBSD, x86_64 | – | `basecreator-vX.Y.Z-freebsd-x86_64.tar.gz` |

## Package managers

| System | Command |
|---|---|
| macOS (Homebrew) | `brew install --cask michalsarna/tap/basecreator` (later `brew upgrade`) |
| Windows (Scoop) | `scoop bucket add creator https://github.com/michalsarna/scoop-bucket`, then `scoop install basecreator` (later `scoop update basecreator`) |
| Windows (winget) | `winget install MichalSarna.BaseCreator` once Microsoft has accepted the package into its catalogue (submitted, waiting for review) |

An Arch Linux (AUR) package is prepared but not published yet.

## Windows
Run the `-setup.exe` installer (Start-menu entry and an uninstaller in *Settings → Apps*) or unpack the `.zip` anywhere and start `basecreator.exe`. The installer is not code-signed, so Windows SmartScreen may warn: *More info → Run anyway*.

**No OpenGL 2 on the computer** (a virtual machine, a remote desktop, only the basic display driver): the window is drawn with DirectX 12, which comes with Windows; there is nothing to set. When neither works the program says so in a message; a newer driver of the graphics card usually helps. If the window opens but is drawn wrong, set `CREATOR_WINDOW=directx` in the environment to use DirectX 12 from the start.

## macOS
Open the `.dmg` for your Mac (*Apple menu → About This Mac* tells you whether it is Apple silicon or Intel) and drag *BaseCreator* to *Applications*. The app is only ad-hoc signed, not notarized: the first time use **right-click → Open → Open**. If macOS says the app is "damaged", remove the quarantine flag once:

```sh
xattr -dr com.apple.quarantine /Applications/BaseCreator.app
```

## Linux
Install the `.deb` (`sudo apt install ./basecreator-vX.Y.Z-linux-amd64.deb`), on Fedora or openSUSE the `.rpm` (`sudo dnf install ./basecreator-vX.Y.Z-linux-x86_64.rpm`, openSUSE: `sudo zypper install ./...`; it needs a recent glibc, so not RHEL / Alma / Rocky 9), or unpack the `.tar.gz` and run `basecreator`. The program needs the usual X11 / Wayland and OpenGL libraries (`libxkbcommon-x11-0`, `libgl1`); the `.deb` and the `.rpm` list them.

## FreeBSD
Unpack the `.tar.gz` and run `basecreator`. It needs a few packages (game controllers go through `libudev-devd`) and an X11 or Wayland desktop (as root):

```sh
pkg install libudev-devd libxkbcommon mesa-libs
```

Built and its tests run on FreeBSD 15.0 (x86_64 only); not yet tried on a FreeBSD desktop. A USB serial device is `/dev/cuaU0` (the user must be in the group `dialer`). To build it from source there: `pkg install rust pkgconf libudev-devd evdev-proto` first.

## From source
```sh
git clone https://github.com/michalsarna/baseCreator
cd baseCreator
cargo run --release -p basecreator
```

## Updates
The program looks for a newer release when it starts (*Settings → Program options…* switches that off), and *Help → Check for updates…* looks at any time.
