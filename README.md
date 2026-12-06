<p align="center"><img src="docs/captures/banniere-en.png" alt="SoleOS: the system that makes your computer simple, fast and secure" width="900"></p>

<p align="center">
<a href="https://github.com/SoleOS-project/SoleOS/releases/latest"><img src="https://img.shields.io/badge/Download-SoleOS%20v1.3-FFC23D?style=for-the-badge&labelColor=0B1020" alt="Download SoleOS v1.3"></a>
</p>

<p align="right"><a href="README.fr.md">Version française</a></p>

# SoleOS

**The system that makes your computer simple, fast and secure.**
No account, no ads, no tracking: a computer that just works, even an old PC.
SoleOS is based on Debian 13, with an interface written in Rust/GTK 4.

<table>
<tr>
<td width="33%" valign="top"><h3>🔋 Efficient</h3>3.5 W at idle, measured on a Chuwi CoreBook Air Plus laptop. On battery, SoleOS dims the screen and puts the processor and Wi-Fi into power saving, all by itself.</td>
<td width="33%" valign="top"><h3>🛡️ Secure</h3>Your files are encrypted. A guard warns you when a program tries to start behind your back. Backups keep 3 months of history: ransomware never replaces your good files.</td>
<td width="33%" valign="top"><h3>✨ Simple</h3>No account, no ads. Three questions at first start, then invisible updates, with automatic rollback if something goes wrong.</td>
</tr>
</table>

> **Quick start**
> 1. Download the ISO from [Releases](https://github.com/SoleOS-project/SoleOS/releases/latest).
> 2. Copy it to a USB stick (for example with balenaEtcher).
> 3. Start the computer from the stick: try SoleOS, then install it (or update it).

## New in v1.3

<table>
<tr>
<td width="33%" valign="top"><img src="docs/captures/sauvegarde.png" alt="Backup"><br><b>Backup with history</b><br>One click, or every week by itself. Get a file back exactly as it was on the day you choose.</td>
<td width="33%" valign="top"><img src="docs/captures/gardien.png" alt="Security guard"><br><b>Security guard</b><br>A program wants to start with SoleOS? You are warned, and you remove it in one click.</td>
<td width="33%" valign="top"><img src="docs/captures/batterie.png" alt="Battery"><br><b>Battery saving</b><br>Automatic savings on battery, live power use and a realistic battery-time estimate.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/captures/reglages.png" alt="Settings"><br><b>More beautiful</b><br>Settings as large coloured cards, choices shown as pictures, sleek dark windows.</td>
<td width="33%" valign="top"><img src="docs/captures/applications.png" alt="Apps"><br><b>Thousands of apps in one click</b><br>Office, photos, music, games: the checked SoleOS selection, and the whole Flathub catalogue.</td>
<td width="33%" valign="top"><img src="docs/captures/imprimantes.png" alt="Printers"><br><b>Printers</b><br>Found automatically on the network, ink cartridges drawn with their level, test page in one click.</td>
</tr>
</table>

<sub>Screenshots in French; SoleOS speaks 6 languages.</sub>

## Screenshots

<p align="center"><img src="docs/captures/bureau.png" width="890" alt="The SoleOS v1.3 desktop"></p>
<p align="center">
<img src="docs/captures/apropos.png" width="440" alt="About SoleOS"> <img src="docs/captures/taille.png" width="440" alt="Display size shown as pictures">
</p>

## Who is it for?

- **Families and seniors**: a computer that asks no questions and does not get messed up.
- **Schools and associations**: free, no account, easy to restore as new.
- **Refurbished PCs**: SoleOS brings an old computer back to life.
- **Small businesses**: simple and secure workstations, backup included (internal use is free).

## Everything SoleOS does

- **Easy**: an app bar on the left, an “S” menu at the bottom left, settings shown as large cards. Three questions at first start, and you are ready.
- **Your files are encrypted**: a 6-digit code (TPM chip) or a password, plus a recovery key on paper.
- **Invisible updates**: prepared on a second copy of the system, applied at restart, with automatic rollback if something goes wrong.
- **New versions without reinstalling**: start from the USB stick of the new version and choose “Update SoleOS”; files, apps, emails, browser, settings and code are all kept.
- **One-click backup** to a USB stick, a disk or a NAS, every week if you like. Nothing is ever deleted from the backup, and older versions of your files are kept for 3 months.
- **Security guard**: you are warned if a program sets itself to start at login, and can remove it in one click.
- **Automatic power saving** on battery: screen, processor and Wi-Fi.
- **Comfort mode**: larger text and a highly visible pointer.
- **Built-in repair**: the system is restored as new while your files are kept (Settings → Repair or reset).
- **Notifications**: new emails shown by an envelope in the bottom bar.
- **Privacy**: no account, no telemetry, nothing is sent without your consent; browser without ads or trackers, third-party cookies blocked.
- **Apps**: LibreOffice, Thunderbird, Chromium, VLC, KeePassXC, and the Flathub catalogue; `.deb` packages and AppImages accepted in a separate space.
- **6 languages**: French, English, Italian, Spanish, German, Simplified Chinese.

## Documentation

- [User guide (PDF, French)](docs/SoleOS-v1-guide-utilisation.pdf)
- [Technical sheet (PDF, French)](docs/SoleOS-v1-fiche-technique.pdf)

## Reporting a problem

In SoleOS: **S** menu → **Report a problem** (a message is prepared with a technical report, without any password).
Or open an *issue* on this repository, describing the computer (brand, model) and the problem.

<details>
<summary><b>Recommended hardware</b></summary>

x86-64 processor (Intel, AMD), 4 GB of memory (8 GB recommended), 32 GB of disk (SSD recommended), UEFI (Secure Boot supported) or BIOS, TPM 2.0 chip recommended. Very recent PC: a recent kernel is offered when starting from the USB stick (Esc) and in Settings → About.

</details>

<details>
<summary><b>Building the ISO image</b></summary>

On a Debian 13 (amd64) machine, as root, with the whole content of this repository in one folder:

```sh
bash construire-iso-soleos.sh
```

Result: `SoleOS-<version>.iso` and its checksum `SoleOS-<version>.iso.sha256`. Copy the ISO to a USB stick (for example with `dd` or balenaEtcher) and start from it: the stick opens in try mode, then offers **Install SoleOS on this computer** (or **Update SoleOS** if it is already installed).

Rebuilding the interface (optional, compiled programs are included):

```sh
cd source/soleos-accueil && cargo build --release
```

> The source code, comments and file names are in French, the project's working language.

</details>

<details>
<summary><b>Repository content</b></summary>

| Folder / file | Purpose |
|---|---|
| `construire-iso-soleos.sh` | ISO build script |
| `soleos-accueil`, `soleos-applications`, `soleos-installateur`, `soleos-bluetooth` | compiled interface (Rust) |
| `soleos-installer`, `soleos-systeme`, `soleos-securite` | system tools (bash): installation, A/B updates, encryption |
| `source/` | source code of the interface and tools |
| `locale/`, `po/` | translations (6 languages) |
| `fonds/`, `polices/`, `craft/` | wallpapers, fonts, icons |
| `outils/` | logo, system files, utilities |
| `docs/` | guide, technical sheet, screenshots, test reports |
| `source/materiel/chuwi-son/` | Chuwi CoreBook Air Plus speakers: [Chuwi-CoreBook-Air-Audio-Fix](https://github.com/avrora13377/Chuwi-CoreBook-Air-Audio-Fix) (MIT licence, thanks to its authors) |

</details>

## Licence

**SoleOS is free, but not for making money with it.**

- ✅ **Free** for individuals, non-profit associations (including when they sell refurbished computers), schools, public administrations, and internal use in companies.
- 💼 **Commercial use** (selling computers with SoleOS, paid services, integration into a product…): a licence is required. Contact: **gdarco7@gmail.com**

Licence: [PolyForm Noncommercial 1.0.0](https://polyformproject.org/licenses/noncommercial/1.0.0/) with additional permissions, see [LICENSE](LICENSE).
SoleOS is provided “as is”, without warranty. Included third-party software (Debian, LibreOffice, Chromium…) keeps its own licences.

© 2026 GDH — created by Giuseppe D'Arco.
