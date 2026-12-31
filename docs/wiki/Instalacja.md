🌐 [English](Installation) · **Polski** · [简体中文](Installation-ZH) · [한국어](Installation-KO)

# Instalacja

Każde wydanie na [stronie Releases](https://github.com/michalsarna/baseCreator/releases) zawiera gotowe pakiety i archiwa dla każdego systemu oraz `SHA256SUMS.txt` do sprawdzenia pobranych plików (`sha256sum -c SHA256SUMS.txt`).

| System | Instalator / pakiet | Archiwum |
|---|---|---|
| Windows 10/11 (64-bit) | `basecreator-vX.Y.Z-windows-x86_64-setup.exe` | `basecreator-vX.Y.Z-windows-x86_64.zip` |
| macOS, Apple silicon (M1 i nowsze) | `basecreator-vX.Y.Z-macos-arm64.dmg` | – |
| macOS, Intel | `basecreator-vX.Y.Z-macos-x86_64.dmg` | – |
| Debian / Ubuntu i pochodne, x86_64 | `basecreator-vX.Y.Z-linux-amd64.deb` | `basecreator-vX.Y.Z-linux-x86_64.tar.gz` |
| Debian / Ubuntu i pochodne, ARM64 | `basecreator-vX.Y.Z-linux-arm64.deb` | `basecreator-vX.Y.Z-linux-arm64.tar.gz` |
| Fedora, openSUSE, x86_64 | `basecreator-vX.Y.Z-linux-x86_64.rpm` | `basecreator-vX.Y.Z-linux-x86_64.tar.gz` |
| Fedora, openSUSE, ARM64 | `basecreator-vX.Y.Z-linux-aarch64.rpm` | `basecreator-vX.Y.Z-linux-arm64.tar.gz` |
| Inny Linux | – | `.tar.gz` powyżej |
| FreeBSD, x86_64 | – | `basecreator-vX.Y.Z-freebsd-x86_64.tar.gz` |

## Menedżery pakietów

| System | Polecenie |
|---|---|
| macOS (Homebrew) | `brew install --cask michalsarna/tap/basecreator` (potem `brew upgrade`) |
| Windows (Scoop) | `scoop bucket add creator https://github.com/michalsarna/scoop-bucket`, potem `scoop install basecreator` (potem `scoop update basecreator`) |
| Windows (winget) | `winget install MichalSarna.BaseCreator`, gdy Microsoft przyjmie pakiet do swojego katalogu (zgłoszony, czeka na przegląd) |

Pakiet dla Arch Linuxa (AUR) jest przygotowany, ale jeszcze nieopublikowany.

## Windows
Uruchom instalator `-setup.exe` (wpis w menu Start i dezinstalator w *Ustawienia → Aplikacje*) albo rozpakuj `.zip` gdziekolwiek i uruchom `basecreator.exe`. Instalator nie jest podpisany, więc Windows SmartScreen może ostrzec: *Więcej informacji → Uruchom mimo to*.

**Komputer bez OpenGL 2** (maszyna wirtualna, zdalny pulpit, tylko podstawowy sterownik ekranu): okno jest rysowane przez DirectX 12, który jest częścią Windowsa; nic nie trzeba ustawiać. Gdy nie działa ani jedno, ani drugie, program mówi o tym w komunikacie; zwykle pomaga nowszy sterownik karty graficznej. Jeśli okno się otwiera, ale jest źle narysowane, ustaw w środowisku `CREATOR_WINDOW=directx`, żeby od razu używać DirectX 12.

## macOS
Otwórz `.dmg` dla swojego Maca (*Menu Apple → Ten Mac* mówi, czy to Apple silicon, czy Intel) i przeciągnij *BaseCreator* do *Programów*. Aplikacja jest podpisana tylko ad hoc, bez notaryzacji: za pierwszym razem użyj **prawy przycisk → Otwórz → Otwórz**. Jeśli macOS pisze, że aplikacja jest „uszkodzona”, jednorazowo usuń flagę kwarantanny:

```sh
xattr -dr com.apple.quarantine /Applications/BaseCreator.app
```

## Linux
Zainstaluj `.deb` (`sudo apt install ./basecreator-vX.Y.Z-linux-amd64.deb`), na Fedorze lub openSUSE `.rpm` (`sudo dnf install ./basecreator-vX.Y.Z-linux-x86_64.rpm`, openSUSE: `sudo zypper install ./...`; wymaga nowego glibc, więc nie RHEL / Alma / Rocky 9), albo rozpakuj `.tar.gz` i uruchom `basecreator`. Program potrzebuje zwykłych bibliotek X11 / Wayland i OpenGL (`libxkbcommon-x11-0`, `libgl1`); pakiety `.deb` i `.rpm` je wymieniają.

## FreeBSD
Rozpakuj `.tar.gz` i uruchom `basecreator`. Program potrzebuje kilku pakietów (kontrolery do gier działają przez `libudev-devd`) i pulpitu X11 albo Wayland (jako root):

```sh
pkg install libudev-devd libxkbcommon mesa-libs
```

Budowany i testowany automatycznie na FreeBSD 15.0 (tylko x86_64); jeszcze niewypróbowany na pulpicie FreeBSD. Urządzenie szeregowe USB to `/dev/cuaU0` (użytkownik musi być w grupie `dialer`). Aby zbudować go tam ze źródeł, najpierw `pkg install rust pkgconf libudev-devd evdev-proto`.

## Ze źródeł
```sh
git clone https://github.com/michalsarna/baseCreator
cd baseCreator
cargo run --release -p basecreator
```

## Aktualizacje
Program sprawdza przy starcie, czy jest nowsze wydanie (*Ustawienia → Opcje programu…* to wyłącza), a *Pomoc → Sprawdź aktualizacje…* robi to w dowolnej chwili.
