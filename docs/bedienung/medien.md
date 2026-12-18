# Medien

[← Inhalt](README.md)

Die Seite **Medien** hat vier Ansichten: den **Player** (Standard),
**Bibliothek**, **Sammlungen** (Playlists) und **Playlist erstellen**. Über
dem Inhalt können Hinweisbanner erscheinen, siehe [Banner](#banner).

## Player

Links Cover, Titelangaben, Zeitleiste, Tasten und Lautstärke; rechts die
Warteschlange.

![Player: Cover, Titel „Crazy“, Titel 2 von 5, Zeitleiste, Tasten (Zufall und Wiederholung an), Lautstärke 8 %, rechts NÄCHSTE TITEL und die Kacheln BIBLIOTHEK und SAMMLUNGEN](bilder/medien-player.png)

- **Cover:** ohne Cover ein Equalizer-Symbol.
- **Titelangaben:** Titel, Interpret, darunter „Titel 3 von 19“,
  „Einzeltitel“ oder „Keine Wiedergabe“. Titel, Interpret und Playlist-Namen
  stehen so da, wie sie in der Datei oder auf dem Handy geschrieben sind
  (#326). Lange Titel werden kleiner
  geschrieben statt abgeschnitten.
- **Zeitleiste:** Position und Dauer (mm:ss, „--:--“ wenn unbekannt).
  Springen durch Antippen oder Ziehen geht noch nicht, dafür gibt es −30 s und
  +30 s.

### Tasten (von links nach rechts)

| Taste | Wirkung | Hinweise |
|---|---|---|
| ![Symbol Zufall](bilder/symbole/shuffle.svg) **Zufall** | Zufallswiedergabe an/aus | an = leuchtet, mit Punkt darunter. **Blass, mit einem Ring statt des Punkts**: Zufall ist an, hat aber keine Wirkung, weil gleichzeitig **Wiederholung: aktueller Titel** gilt (siehe unten) |
| ![Symbol Zurück](bilder/symbole/skip_previous.svg) **Zurück** | ab 3 s Spielzeit: Titel von vorn; sonst vorheriger Titel | ab 3 s immer aktiv, auch auf dem ersten Titel und bei Einzeltiteln. Darunter nur, wenn es einen vorherigen gibt: bei Wiederholung des Titels derselbe, bei Wiederholung der Playlist der letzte, bei Zufall der zuvor gespielte (#33) |
| ![Symbol −30 s](bilder/symbole/replay_30.svg) **−30 s** | 30 Sekunden zurück | am Titelanfang bleibt es bei 0:00 |
| ![Symbol Wiedergabe](bilder/symbole/play_arrow.svg) ![Symbol Pause](bilder/symbole/pause.svg) **Wiedergabe/Pause** | pausieren bzw. fortsetzen; nach **Stopp** startet der letzte Titel von vorn | immer antippbar (außer solange ein Befehl läuft). Hat das Backend gar keinen Titel, steht kurz „Nichts zum Abspielen – bitte einen Titel oder eine Playlist wählen.“ (#252) |
| ![Symbol +30 s](bilder/symbole/forward_30.svg) **+30 s** | 30 Sekunden vor | nicht über das Titelende hinaus |
| ![Symbol Weiter](bilder/symbole/skip_next.svg) **Weiter** | nächster Titel | am Ende der Warteschlange gesperrt, außer Wiederholung ist an |
| ![Symbol Wiederholung](bilder/symbole/repeat.svg) **Wiederholung** | jedes Antippen schaltet weiter: **aus → Playlist → aktueller Titel → aus** | aus = grau; Playlist = ![Symbol Wiederholung](bilder/symbole/repeat.svg) leuchtet; aktueller Titel = ![Symbol Titel wiederholen](bilder/symbole/repeat_one.svg) leuchtet |

Ohne geladenen Titel sind −30 s und +30 s grau. Solange ein Befehl noch beim
Backend in Arbeit ist, sind Zurück, −30 s, Wiedergabe/Pause, +30 s und Weiter
kurz gesperrt. Einen Stopp-Knopf gibt es nicht, und keine
Taste reagiert auf langes Drücken.

Zufall und Wiederholung merkt sich das Backend, auch über einen Neustart.

**Zufall und „aktueller Titel wiederholen“ zusammen:** Die Wiederholung des
Titels hat Vorrang. Es läuft immer wieder derselbe Titel, der Zufall ändert
daran nichts. CarNine schaltet nichts um, beide Einstellungen bleiben, wie man
sie gesetzt hat. Man sieht es an zwei Stellen:

- Das Zufall-Symbol ist **blass** und hat statt des Punkts einen **Ring**.
- Tippt man Zufall oder Wiederholung so an, dass beide zusammentreffen, steht
  **3 Sekunden** lang statt „Titel 2 von 5“ der Hinweis „Titel wird wiederholt,
  Zufall ohne Wirkung“. Danach bleibt das blasse Symbol.

Zufall wirkt wieder, sobald die Wiederholung auf **aus** oder **Playlist**
steht. Beim Start kommt der Hinweis nicht; dort sieht man nur das blasse
Symbol.

### Lautstärke

- **Lautsprecher-Symbol** (![Symbol Lautsprecher](bilder/symbole/volume_up.svg), stumm ![Symbol stumm](bilder/symbole/volume_off.svg)): stumm schalten; noch einmal antippen stellt den
  vorherigen Wert wieder her.
- **Schieberegler** 0–100 mit Prozentanzeige. Bis das Backend den echten Wert
  meldet, steht dort 100 %.
- Nach einem Neustart stellt das Backend den zuletzt gespeicherten Wert
  wieder her, auch 0. Gibt es keinen gespeicherten Wert, beginnt es bei 50 %
  (#47).
- Die Prozente folgen dem Gehör: Ein Wert klingt über HDMI (Lautsprecher im
  Display) und über die Kopfhörerbuchse des Pi
  ([Klinke](begriffe.md)) etwa gleich laut (#65).

### Warteschlange

Die Warteschlange steht rechts im Player (Bild oben am Anfang des Kapitels).

- **NÄCHSTE TITEL** listet die Warteschlange; der laufende Titel ist
  eingerahmt. **Antippen eines Eintrags springt zu diesem Titel.**
- Läuft ein Einzeltitel (aus der Bibliothek oder von außen gestartet), steht
  nur er in der Liste, nicht mehr die Playlist davor. Spielt das Backend
  inzwischen eine andere Liste als die angezeigte, startet ein Tipp nichts;
  die Liste wird dann still neu geladen, und der nächste Tipp gilt (#252).
- Die Liste folgt dem laufenden Titel: Er steht als zweite Zeile, darüber der
  Titel davor, darunter die nächsten. Das gilt beim Öffnen der Seite, beim
  Ausklappen der Warteschlange, bei einer neuen Playlist und bei jedem
  Titelwechsel, auch mit Zufall. Ist der Titel nah, gleitet die Liste hin, ist
  er weit weg, springt sie. Hat man selbst gescrollt, bleibt die Liste dort
  bis zum nächsten Titelwechsel (#216).
- Unten zwei Kacheln: **BIBLIOTHEK** und **SAMMLUNGEN**.

Die schmale Leiste mit dem Pfeil klappt die Warteschlange ein und aus.
Alternativ:

- **Öffnen:** auf dem Player nach links wischen
- **Schließen:** auf dem Player nach rechts wischen

Eingeklappt wird der Player etwas größer und sieht so aus:

![Player mit eingeklappter Warteschlange, rechts am Rand nur der Pfeil](bilder/medien-warteschlange.png)

### Musik vom Handy

Ist ein Handy gekoppelt und verbunden ([Optionen → Bluetooth](optionen.md#bluetooth)),
spielt CarNine seine Musik, sobald das Handy Ton schickt (#284). Die eigene
Musik pausiert dabei und läuft danach nicht von selbst weiter. Der Player zeigt
dann das Handy:

![Player mit Musik vom Handy: Bluetooth-Symbol statt Cover, Titel „Sunshine Of My Life“, darunter „Handy (…)“ und das Album, nur die Tasten Zurück, Pause und Weiter, Lautstärke 8 %, in der Warteschlange nur die Zeile „Handy (…)“ (Handyname unkenntlich gemacht)](bilder/medien-handy.png)

- statt des Covers ein **Bluetooth-Symbol**
- Titel und Interpret vom Handy, darunter „Handy (&lt;Name&gt;)“ und das Album, wenn
  das Handy es meldet
- den Fortschritt, wenn das Handy die Länge meldet (nur Anzeige)
- nur **Vorheriger Titel**, **Wiedergabe/Pause** und **Nächster Titel**; sie
  steuern das Handy. Zufall, Wiederholen und ±30 s gibt es dafür nicht. Die
  **Lautstärke** bleibt wie gewohnt.
- in der Warteschlange nur die Zeile „Handy (&lt;Name&gt;)“; die Liste des Handys
  wird nicht gelesen. **BIBLIOTHEK** und **SAMMLUNGEN** bleiben: ein eigener
  Titel pausiert das Handy.

Wird das Handy getrennt (am Handy oder weil es außer Reichweite ist), zeigt der
Player sofort wieder die eigene Musik.

## Bibliothek

Erreichbar über die Kachel **BIBLIOTHEK** unter der Warteschlange; der Pfeil
oben links führt zurück zum Player.

![Bibliothek mit „Aerosmith“ im Suchfeld, Titel mit Interpret und Dauer, rechts oben RESCAN](bilder/medien-bibliothek.png)

- **Suchfeld** „Titel oder Interpret suchen“: öffnet die
  [Bildschirmtastatur](tastatur.md), sucht 300 ms nach dem letzten
  Tastendruck. Gefunden wird auch über den Dateipfad (z. B. Albumordner). Das
  × leert das Feld.
- **RESCAN** (![Symbol Neu einlesen](bilder/symbole/refresh.svg) neben dem Suchfeld): liest den Musikordner neu ein;
  während eines Scans grau. Eine Statuszeile zeigt „Scan läuft …“ bzw.
  „x verarbeitet, y importiert“ oder „Scan fehlgeschlagen“.
  Ein Scan liest nur neue und geänderte Dateien (erkannt an Größe und
  Änderungszeit). Wird das Backend während eines Scans
  beendet, bleiben alle Titel verfügbar, und der nächste Scan macht mit dem
  Rest weiter (#43).
- **Antippen eines Titels spielt ihn als Einzeltitel** (das ![Symbol Wiedergabe](bilder/symbole/play_arrow.svg) am Zeilenende
  zeigt das nur an, es ist kein eigener Knopf). Die Bibliothek bleibt dabei
  offen, es geht nicht automatisch zum Player.
- Nicht abspielbare Dateien sind rot markiert („NICHT VERFÜGBAR“) und
  gesperrt.

### Tipp: eigene Sammlung mit Covern versorgen

Die Bibliothek zeigt ein Cover, wenn das Backend beim Einlesen eines findet:
zuerst das in die Datei eingebettete Bild, sonst ein Bild im selben Ordner
(`cover.jpg`, `cover.png`, `folder.jpg`, `folder.png` oder `AlbumArt…jpg/png`
wie vom Windows Media Player). Ohne Cover steht das Equalizer-Symbol da.
Eingelesen werden in der Standard-Konfiguration nur MP3, FLAC und Ogg
(`supported_formats`), WMA-Dateien erscheinen nicht.

Fehlen bei MP3-Dateien die Cover, hilft
[FindMediaInfo](https://github.com/DerKleinePunk/FindMediaInfo) (Python, am PC):
Es sucht die Dateien ohne eingebettetes Cover, holt passende Bilder über die
Deezer-API, zeigt unsichere Treffer in einer HTML-Seite zur Prüfung und bettet
die bestätigten Cover in die Dateien ein.

```
python -m mp3cover scan <musikordner>        # MP3s ohne Cover finden
python -m mp3cover fetch missing_covers.json # Cover suchen, review.html prüfen
python -m mp3cover embed missing_covers.json # bestätigte Cover einbetten
```

Danach die Dateien in den Musikordner kopieren (oder per
[USB-Stick](#banner)) und in der Bibliothek **RESCAN** antippen. Beim Einlesen
werden die Cover auch bei schon bekannten Titeln neu übernommen.

## Sammlungen (Playlists)

Erreichbar über die Kachel **SAMMLUNGEN**.

![Sammlungen: sechs Playlists mit ▶ am Zeilenende, rechts oben +](bilder/medien-playlists.png)

- ![Symbol Hinzufügen](bilder/symbole/add.svg) oben rechts: neue Playlist anlegen (siehe unten).
- **Zeile antippen:** Playlist öffnen (Detailansicht).
- ![Symbol Wiedergabe](bilder/symbole/play_arrow.svg) **am Zeilenende:** Playlist sofort starten; die Liste bleibt offen.

### Playlist-Detail

![Playlist „Roadtrip“ mit Cover neben dem Namen, oben Stift, Papierkorb und PLAYLIST STARTEN, fünf Titel mit ✕ am Zeilenende, unten Titel hinzufügen](bilder/medien-playlist-detail.png)

- Neben dem Namen steht das Cover des ersten Titels der Playlist, der eines hat.
- **PLAYLIST STARTEN** oben rechts startet die Playlist und wechselt zum
  Player. Gesperrt, wenn die Playlist leer ist.
- Links davon zwei Knöpfe: ![Symbol Stift](bilder/symbole/edit.svg) **Stift** = Playlist umbenennen (siehe unten),
  ![Symbol Papierkorb](bilder/symbole/delete_outline.svg) **Papierkorb** = Playlist löschen. Das Löschen fragt vorher „Playlist
  löschen?“ und lässt sich nicht rückgängig machen; die Titel bleiben in der
  Bibliothek. Läuft die Playlist gerade, spielt der laufende Titel als
  Einzeltitel weiter.
- Die Einträge zeigen Titel, Interpret, Dauer; der gerade laufende ist
  eingerahmt. **Einträge sind nicht antippbar** – zu einem Titel springen geht
  über die Warteschlange im Player.
- Das ![Symbol Entfernen](bilder/symbole/close.svg) am Zeilenende nimmt den Titel aus der Playlist, **ohne
  Rückfrage**. Der Titel bleibt in der Bibliothek und lässt sich über **Titel
  hinzufügen** wieder aufnehmen. Wird der laufende Titel entfernt, geht der
  Player zum folgenden Titel.
- Titel, die nicht mehr in der Bibliothek sind, stehen rot da („Titel nicht
  mehr in der Bibliothek“). Auch sie lassen sich mit dem ![Symbol Entfernen](bilder/symbole/close.svg) entfernen.
- Schlägt Löschen oder Entfernen fehl, steht kurz „Befehl fehlgeschlagen“ über
  der Liste.
- **Titel hinzufügen** unten öffnet die Auswahl.

### Titel hinzufügen

Dieselbe Liste wie die Bibliothek (mit Suche und RESCAN), aber
**Antippen fügt den Titel der Playlist hinzu**. Das Symbol rechts zeigt:
Hinzufügen-Symbol ![Symbol Zur Playlist hinzufügen](bilder/symbole/playlist_add.svg) = noch nicht drin, Kreisel = wird
hinzugefügt, ![Symbol Haken](bilder/symbole/check.svg) = drin. Ist ein Titel schon enthalten, erscheint kurz „Titel
ist bereits in der Playlist“.

![Titel hinzufügen: Titel mit ✓ sind schon in der Playlist, einer mit dem Hinzufügen-Symbol noch nicht](bilder/medien-titel-hinzufuegen.png)

### Playlist umbenennen

![Playlist umbenennen: im Feld „Roadtrip“ markiert, Zähler 8/40, darunter Speichern und die Tastatur](bilder/medien-playlist-umbenennen.png)

Der Stift in der Playlist-Detailansicht öffnet dieselbe Seite wie beim Erstellen,
mit dem Titel **PLAYLIST UMBENENNEN**. Das Feld steht schon mit dem alten Namen
da, der Knopf darunter heißt **Speichern**.

- Gespeichert wird mit **Speichern** oder mit „Fertig“ auf der
  Bildschirmtastatur. Bei leerem Namen ist der Knopf gesperrt.
- Die Fehlermeldungen sind dieselben wie beim Erstellen. Bleibt der Name
  unverändert, schließt die Seite ohne Rückfrage.
- Der Pfeil oben links bricht ab und führt zurück zur Playlist-Detailansicht.
- Die Playlist rückt in der Liste an die Stelle, die ihr neuer Name verlangt
  (alphabetisch).

### Playlist erstellen

![Playlist erstellen: leeres Feld „Name der Playlist“, Zähler 0/40, darunter der gesperrte Knopf Erstellen und die Tastatur](bilder/medien-playlist-erstellen.png)

- Das Feld „Name der Playlist“ (höchstens 40 Zeichen) hat sofort den Fokus.
- **Angelegt wird mit dem Knopf „Erstellen“** unter dem Feld (gesperrt, solange
  der Name leer ist) oder mit „Fertig“ auf der Bildschirmtastatur. Der Knopf
  bleibt über der geöffneten Tastatur sichtbar.
- Fehlermeldungen: „Bitte einen Namen eingeben“, „Eine Playlist mit diesem
  Namen existiert bereits“.
- Danach geht es direkt zu **Titel hinzufügen** für die neue Playlist.
- Der Pfeil oben links führt hier zum **Player**, nicht zu den Sammlungen.

## Banner

Erscheinen oben auf der Medienseite.

| Banner | Wann | Bedienung |
|---|---|---|
| Verbindungsbanner „Die Verbindung zum Backend wurde unterbrochen …“ (rote Wolke) | Backend nicht erreichbar | **ERNEUT VERSUCHEN** verbindet sofort; sonst automatisch alle 0,5–5 s. Verdeckt die anderen Banner. |
| **ffmpeg fehlt** (rotes Warndreieck) | Das Backend kann ffprobe/ffmpeg nicht starten. Titel werden dann ohne Interpret, Dauer und Cover eingelesen. | **RESCAN** startet einen neuen Scan, das Banner verschwindet dabei. Fehlt ffmpeg weiter, kommt es zurück. Nach einem Neustart des Backends mit installiertem ffmpeg verschwindet es von selbst (#83). Es lässt sich nicht schließen. |
| **USB-Stick „…“ gefunden – n Titel übernehmen?** | Stick mit dem Volume-Label **MUSIK** und passenden Dateien steckt | **ÜBERNEHMEN** kopiert die Titel und liest danach neu ein (Fortschritt in der Bibliothek); **SCHLIESSEN** verwirft den Hinweis. Verschwindet von selbst nur, wenn der Stick abgezogen wird; steckt man ihn wieder ein, kommt der Hinweis erneut. |
| „Kein Audio-Ausgang – bitte den Tonausgang prüfen (HDMI oder Klinke)“ (rote Zeile unter der Kopfleiste, auf jeder Seite) | Das Backend hat keinen Tonausgang, siehe [ohne Audio-Gerät](verhalten.md#ohne-audio-gerät), auch wenn der Ton während der Wiedergabe abreißt; der Player pausiert dann (#56, #59) | kein Knopf; verschwindet von selbst, sobald ein Ausgang da ist |
| **Befehl fehlgeschlagen** / **Kein weiterer Titel in der Warteschlange** / **Nichts zum Abspielen – bitte einen Titel oder eine Playlist wählen.** (Fehlersymbol) | Eine Taste des Players ging nicht durch, z. B. **Weiter** ohne Antwort vom Backend; der zweite Text bei **Weiter**/**Zurück** am Ende der Warteschlange (#32); der dritte bei **Wiedergabe**, wenn das Backend keinen Titel hat (#252) | **SCHLIESSEN**, sonst nach 4 s weg |

![Banner „ffmpeg fehlt: Titel werden ohne Interpret, Dauer und Cover eingelesen …“ mit RESCAN über dem Player](bilder/medien-ffmpeg-fehlt.png)

Das Bild vom Verbindungsbanner steht unter
[Wenn das Backend nicht erreichbar ist](verhalten.md#wenn-das-backend-nicht-erreichbar-ist).

## Wohin führt „Zurück“?

| Ansicht | Pfeil oben links führt zu |
|---|---|
| Bibliothek, Sammlungen, Playlist erstellen | Player |
| Playlist-Detail | Sammlungen |
| Playlist umbenennen | Playlist-Detail |
| Titel hinzufügen | vorherige Ansicht (Detail oder Sammlungen) |
