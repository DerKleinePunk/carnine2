# Am Linux-PC ausprobieren

[← Übersicht](README.md)

Wer kein Gerät im Auto hat, kann CarNine auf einem normalen Linux-PC oder
Notebook ausprobieren. Die Oberfläche läuft dort in einem eigenen Fenster mit
1024 × 600 Pixeln, genau wie auf dem 7-Zoll-Panel, und lässt sich mit der Maus
bedienen. Das Skript `run_linux.sh` aus dem Repository prüft die Werkzeuge,
baut Backend und Oberfläche und startet beides. Es braucht kein root zum
Starten, installiert nichts ins System und richtet keine Dienste ein.

Das ist eine **Vorführ-Fassung**. Was fehlt, steht unter
[Was anders ist als im Auto](#was-anders-ist-als-im-auto).

## Was man braucht

- Einen PC mit **x86_64** (64 Bit) und **Debian 13 (trixie)** oder einem
  Ableger davon, z. B. BunsenLabs auf Basis von Debian 13. Gemacht und
  getestet ist es nur für Debian 13; Debian 12 unterstützen wir nicht.
- Eine grafische Sitzung. Getestet ist **X11**.
- Platz im Benutzerverzeichnis: Werkzeuge und Bau brauchen etwa **4 GB**,
  Karte und Ortssuche für Hessen entpackt knapp **3 GB**. Dazu kommen die
  Systempakete aus Schritt 1.
- Netz für den ersten Bau. Danach läuft CarNine ohne Netz.
- Den **Freigabe-Link zu einem Kartenpaket**. Den gibt es bei dem, der das
  Kartenpaket weitergibt.

Auf einem schwachen Rechner (z. B. ein Netbook mit 2 Kernen) dauert der erste
Bau lange, eher Stunden als Minuten. Danach baut das Skript nur noch, was sich
geändert hat.

## Einmal einrichten

Alles im Terminal als **normaler Benutzer**. Nur `apt` braucht `sudo`.

1. **Pakete installieren:**

   ```sh
   sudo apt install build-essential clang cmake ninja-build pkg-config \
     libgtk-3-dev liblzma-dev libasound2-dev protobuf-compiler ffmpeg \
     alsa-utils pulseaudio-utils rsync git curl unzip xz-utils psmisc zstd
   ```

   `zstd` braucht nur das Entpacken der Kartendaten (Schritt 5).

2. **Rust installieren** über rustup. Das Rust aus Debian 13 (1.85) ist zu
   alt, gebraucht wird mindestens 1.88:

   ```sh
   curl -sSf https://sh.rustup.rs | sh
   ```

   Die Rückfrage mit Enter bestätigen (Standardinstallation). Danach das
   Terminal schließen und ein neues öffnen, damit `cargo` gefunden wird.

3. **Flutter 3.47.5 holen:**

   ```sh
   git clone -b 3.47.5 https://github.com/flutter/flutter.git ~/flutter
   echo 'export PATH="$HOME/flutter/bin:$PATH"' >> ~/.bashrc
   ```

   Auch danach ein neues Terminal öffnen. Beim ersten Aufruf lädt Flutter
   noch eigene Teile nach.

4. **CarNine holen:**

   ```sh
   git clone -b feature/backend https://github.com/DerKleinePunk/carnine2.git ~/carnine2
   ```

5. **Kartendaten ablegen:** Den Freigabe-Link im Browser öffnen. Aus dem
   Kartenpaket (Ordner `karten-hessen` o. ä.) diese Dateien herunterladen:
   - `map.mbtiles.zst`, die Karte (nötig),
   - `germany_names.db.zst`, die Ortssuche (nötig),
   - `contours.mbtiles.zst`, die Höhenlinien (wahlweise).

   Die Routing-Dateien (`valhalla_tiles.tar`, `routing-*`) braucht man am PC
   nicht.

   Dann entpacken und in den Ordner `~/carnine-maps` legen:

   ```sh
   mkdir -p ~/carnine-maps
   zstd -d ~/Downloads/map.mbtiles.zst -o ~/carnine-maps/map.mbtiles
   zstd -d ~/Downloads/germany_names.db.zst -o ~/carnine-maps/germany_names.db
   ```

   Mit Höhenlinien zusätzlich:

   ```sh
   zstd -d ~/Downloads/contours.mbtiles.zst -o ~/carnine-maps/contours.mbtiles
   ```

   Liegen die Downloads woanders, den Pfad anpassen. Den Ordner
   `~/carnine-maps` nicht schreibgeschützt ablegen: Beim ersten Start legt
   CarNine dort neben der Ortssuche einen Wortindex an (für die Suche mit
   Tippfehlern).

6. **Musik** (wahlweise): Lieder in `~/Musik` legen. Ohne diesen Ordner
   spielt CarNine ein Testlied.

7. **Prüfen**, ob alles da ist:

   ```sh
   cd ~/carnine2
   ./run_linux.sh --check
   ```

   Fehlt etwas, nennt das Skript es, bei fehlenden Paketen samt der
   `apt`-Zeile. Ist alles da, steht dort „All tools there.“

## Starten und beenden

```sh
cd ~/carnine2
./run_linux.sh
```

Das Skript baut, was sich geändert hat, startet das Backend und öffnet dann
das Fenster mit der Oberfläche. Beim ersten Mal dauert das lange (siehe oben).

| Aufruf | Wirkung |
|---|---|
| `./run_linux.sh` | prüfen, bauen, was sich geändert hat, starten |
| `./run_linux.sh --no-build` | den letzten Bau wieder starten, ohne zu bauen |
| `./run_linux.sh --check` | nur prüfen, ob alle Werkzeuge da sind |

**Beenden:** das Fenster schließen oder im Terminal **Strg+C**. Das beendet
Oberfläche und Backend zusammen. Läuft CarNine schon, lehnt ein zweiter Start
ab.

**Musik:** Bei jedem Start liest CarNine den Musikordner im Hintergrund
ein. Bei viel Musik dauert das etwas; bis dahin fehlen Lieder in der
Bibliothek. Kommt während des Laufs neue Musik in den Ordner, auf der
Seite **Medien** die Kachel **BIBLIOTHEK** öffnen und **RESCAN** drücken
([Medien](medien.md#bibliothek)).

**Neue Fassung holen:**

```sh
cd ~/carnine2
git pull
./run_linux.sh
```

Alles, was CarNine beim Laufen schreibt (Einstellungen, Datenbank, Logs),
liegt in `~/carnine2/build/linux-dev/`. Wer neu anfangen will, löscht diesen
Ordner; die Kartendaten in `~/carnine-maps` bleiben.

## Was anders ist als im Auto

- **Keine Route:** Am PC gibt es kein Routing. Die Karte zeigt keine Route,
  und die Zielführung startet nicht. Die Ortssuche ist dabei.
- **Eigene Position:** Statt einer GPS-Maus fährt eine aufgezeichnete
  Demo-Fahrt als eigene Position; die Linie der Fahrt wird nicht gezeichnet.
- **Karte:** immer flutter_map, nicht MapLibre.
- **Keine Rückfahrkamera, keine gesprochenen Ansagen, keine GPS-Maus, kein
  Bluetooth, kein Netzteil:** Am PC ist nichts davon eingerichtet.
- **Lautstärke:** CarNine stellt die Lautstärke über den Regler `PCM` der
  Soundkarte, gibt es den nicht, über `pactl` (PulseAudio bzw. PipeWire).
  Bleibt es stumm, die Lautstärke des Systems prüfen.

## Wenn etwas nicht geht

- **„command not found: cargo“ oder „flutter“:** Nach Schritt 2 oder 3
  kein neues Terminal geöffnet. Neues Terminal öffnen und noch einmal.
- **Karte bleibt leer:** Im Terminal steht dann „no map found“. Liegt
  `map.mbtiles` in `~/carnine-maps`?
- **Ortssuche fehlt:** „no place names index found“: `germany_names.db`
  fehlt in `~/carnine-maps`.
- **Bau bricht ab, weil der Speicher nicht reicht:** Das Skript baut mit zwei
  Jobs gleichzeitig. Mit einem geht es langsamer, braucht aber weniger
  Speicher: `CARNINE_BUILD_JOBS=1 ./run_linux.sh`.

Technische Einzelheiten (alle Einstellungen über Umgebungsvariablen, was das
Skript genau tut) stehen in
[docs/07, Abschnitt 3.5](../07-deployment.md#35-run-on-a-linux-desktop-debian-13-gtk-window).
