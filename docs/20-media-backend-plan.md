# Media Backend Plan

## Zweck

Dieses Dokument ist die gemeinsame Arbeitsgrundlage fuer die erste Backend-
Unterstuetzung des Audio-Mediaplayers. Es fasst die bestaetigten fachlichen
Entscheidungen und die geplante Reihenfolge zusammen. Es ersetzt weder die
Architekturentscheidungen in `09-architecture-decisions.md` noch die Aufgaben-
liste in `17-ideas-roadmap.md`.

**Stand Dezember 2026 (nach 0.23.0):** Die erste Version ist umgesetzt, ebenso
der Audio-Output-Rewrite (Phasen 1 bis 6). Phase 6 kam mit den
Abbiegeansagen (ADR-025, [26](26-turn-announcements.md)): Ansagen laufen als
eigene Quelle über die Musik, die Musik wird dabei leiser. Das Handy kam als
zweite Musikquelle dazu ([28](28-music-from-phone.md)). Offen sind die Punkte
unter „Nicht Teil der ersten Version“. Wo der Code von diesem Plan abweicht,
steht das beim jeweiligen Abschnitt; der Umsetzungsstand in ADR-016 fasst es
zusammen. Abschnitte mit „Stand v0.9.x“ beschreiben den Stand von damals.

Vor der Umsetzung gilt: Wenn eine neue Anforderung diesem Dokument
widerspricht, muss zuerst die Dokumentation und gegebenenfalls der passende ADR
aktualisiert werden. Danach darf der Proto-Vertrag oder Backend-Code geaendert
werden.

## Ziel der ersten Version

Das Rust-Backend besitzt einen eigenstaendigen Audio-Player fuer lokale
Audiodateien. Das Flutter-Frontend steuert ihn ueber gRPC und zeigt seinen
Zustand an. Der Player muss auch ohne Flutter laufen koennen.

Die erste Version konzentriert sich auf:

- lokale Dateien auf der internen Festplatte
- mehrere konfigurierbare Medienordner
- MP3, FLAC und OGG, soweit der ausgewaehlte Debian-Audio-Stack sie unterstuetzt
- Media-Datenbank in SQLite
- explizit von der UI angeforderten vollstaendigen Rescan
- USB-Musikimport nach ausdruecklicher Bestaetigung durch die UI
- Metadatenimport aus den Audiodateien
- Suche im Backend nach Titel und Interpret
- gespeicherte Playlists
- temporaere Queue
- Play, Pause, Stop, Next und Previous
- Repeat: aus, Queue und einzelner Titel
- Player-, Bibliotheks- und Audio-Ereignisstreams

## Audio-Output-Rewrite

Der fruehere externe Prozesspfad ist entfernt (b3bd847): `cpal` ist die
einzige Wiedergabe-Engine, `aplay`/`paplay` gibt es nur noch im Beispiel
`examples/external_ffmpeg_spike.rs`. Der Grund fuer den Umbau: Ein neuer `aplay`- oder `paplay`-Prozess
pro Titelwechsel fuehrt zusammen mit Prozesssignalen und Pipes zu Knacken,
Underruns und schwer kontrollierbaren Abbruchzustaenden.

Die Zielarchitektur verwendet einen dauerhaft geoeffneten `cpal`-Ausgang und
einen zentralen Backend-AudioManager:

```text
Musikdecoder --------> Musikpuffer ----\\
Navigationdecoder ---> Navigationspuffer -> cpal-Outputstream -> ALSA
Sprachdecoder -------> Sprachpuffer ---/
Systemklang ---------> Systempuffer --/
```

Der cpal-Callback mischt nur vorbereitete, begrenzte Audiobloecke. Er darf
nicht blockieren, allozieren, loggen, Dateien lesen oder Decoderarbeit
ausfuehren. Decoder und Steuerlogik laufen ausserhalb des Callbacks.

### Rewrite-Phasen

Stand v0.9.3: Phasen 1 bis 5 sind umgesetzt (`audio_source.rs`,
`audio_mixer.rs`, `cpal_audio_engine.rs`, `RetryingAudioEngine` in
`audio_engine.rs`). Phase 6 kam mit 0.14.0 (Abbiegeansagen, `voice.rs`).

1. Synthetischer cpal-Spike mit dauerhaftem Ausgang, Musikkanal, zweitem
   Testkanal, Gain-Fades und Quellenwechsel.
2. Ringpuffer und Decoder-Quelle fuer eine lokale Audiodatei.
3. ALSA-Test auf dem Raspberry Pi mit Messung von Underruns und Prozessstatus.
4. AudioManager-Adapter hinter der bestehenden `AudioEngine`-Schnittstelle.
5. Integration in `MediaPlayer` und AudioService-Ereignisse.
6. Navigation, Sprache und Ducking als weitere Quellen.

### Rewrite-Akzeptanzkriterien

- Kein `SIGSTOP`/`SIGCONT` fuer normale Audiozustandswechsel.
- Kein neuer `aplay`-Prozess bei Pause, Resume oder Titelwechsel.
- Der cpal-Ausgang bleibt waehrend der Backend-Laufzeit geoeffnet.
- Fade-out, Quellenentfernung und Titelwechsel sind auf dem Pi knacksfrei.
- Keine ALSA-Underruns waehrend Pause, Resume oder Quellenwechsel.
- Kein Busy-Wait: Der Decoderthread verbraucht im eingeschwungenen Zustand
  praktisch keine CPU. Der Ringpuffer ist fast immer voll, weil FFmpeg weit
  schneller als Echtzeit dekodiert - das ist der Normalfall und darf nicht
  aktiv abgewartet werden.
- Musik, Navigation und Sprache koennen spaeter unabhaengig geduckt und
  gemischt werden.
- Der Protobuf-Vertrag bleibt waehrend des Spikes unveraendert.

### Naechste Audio-Meilensteine

Jeder Schritt wird separat getestet und committed. Stand v0.9.3: Meilensteine
1 bis 5 sind erledigt, der produktive `MediaPlayer` laeuft auf der cpal-Engine.
Offen ist Meilenstein 6.

1. **Decoderquelle:** Einen wiederverwendbaren Decoder-Thread mit begrenztem
  Stereo-Ringpuffer kapseln. Der Baustein liefert PCM-Frames, kennt weder
  cpal noch gRPC und kann kontrolliert beendet werden.
2. **Mixer-Quelle:** Den `AudioMixer` mit einer laufenden Decoderquelle statt
  vorbereiteter Testvektoren speisen. Pause, Fade und Quellenende werden
  ohne Hardware getestet.
3. **cpal-Output:** Den Mixerblock-Adapter mit einer echten Decoderquelle auf
  WSL und danach auf dem Pi testen. Dabei werden Underruns, Quellenwechsel
  und Stop-Verhalten protokolliert.
4. **AudioEngine-Adapter:** Eine neue Engine hinter der bestehenden
  `AudioEngine`-/`Playback`-Schnittstelle bereitstellen. Noch kein Proto- oder
  Flutter-Change.
5. **MediaPlayer-Integration:** Play, Pause, Stop, Next und Previous auf die
  neue Engine umstellen und bestehende Regressionstests erweitern.
6. **AudioService-Quellen:** Musik, Navigation, Sprache und Systemklänge als
  priorisierte Mixerquellen modellieren; erst danach UI- und Proto-Erweiterung
  prüfen.

**Commit-Regel:** Nach jedem Meilenstein muessen Formatter, fokussierte Tests,
die vollstaendige Backend-Test-Suite und `git diff --check` erfolgreich sein.

### Audio-Logging-Konvention

Jede Audioquelle wird ueber ihren gesamten Lebenszyklus mit strukturierten
Tracing-Ereignissen beobachtbar gemacht:

```text
source_started
source_pause_requested
source_resume_requested
source_stop_requested
decoder_stopped
source_removed
```

Die Ereignisse enthalten nach Moeglichkeit `source_id`, Medienpfad,
Samplerate, Kanalzahl, Backend und `decoded_samples`. Fehler werden mit
`error!` beziehungsweise einem strukturierten Fehlerfeld protokolliert.
Der Echtzeit-cpal-Callback bleibt frei von Logging, Datei-I/O, Blockierung und
Allokationen; dort werden nur vorbereitete Audiobloecke verarbeitet.

## Nicht Teil der ersten Version

Diese Punkte bleiben bewusst auf der Todo-Liste:

- Einstellungen fuer Medienordner und Resume-Modus in der UI
- Queue bearbeiten, umsortieren und einzelne Eintraege entfernen
- M3U-Import und -Export
- Party-Modus
- Gapless Playback und Cross-Fading
- Equalizer und SoundCurve
- Video
- getrennte Lautstaerkegruppen
- vollstaendige Audio-System-Policy
- mehrere konkurrierende Steuerclients
- Wiedererkennung verschobener Dateien ueber Hashes

Inzwischen umgesetzt und deshalb nicht mehr in der Liste: USB-Import
(`ImportMusicVolume` mit Kopiervorgang), direkte Titelauswahl
(`PlayQueueEntry`), Spulen um ±30 s (`Seek`, #8) und Shuffle
(`SetShuffleMode`, #9).

## Service-Grenzen

Alle Services bleiben in der einen Datei `src/proto/carnine.proto`:

### CarnineService

Bestehende Schnittstelle fuer CAN-Daten waehrend der aktuellen Aufbauphase.
Generische Command-RPCs gehoeren nicht zum Vertrag. Eine spaetere fachliche
Schnittstelle fuer Fahrzeugdaten und eine getrennte Schnittstelle fuer die
Fahrzeug-Ansteuerung werden separat definiert.

### MediaService

Zustaendig fuer:

- Service-Version
- Medienbibliothek und Quellen
- vollstaendigen Rescan
- Backend-Suche
- Playlists
- Queue
- Player-Steuerung
- Player-Zustand
- Player-Ereignisse
- Bibliotheks-Ereignisse

### AudioService

Zustaendig fuer den zentralen Audio-Manager und seine Ereignisse. Er
transportiert keine Audiodaten. Er soll spaeter unter anderem Musik,
Systemklaenge und Navigationsansagen koordinieren.

`MediaService`, `AudioService` und `NavigationService` haben eine dreiteilige
Version mit `major`, `minor` und `patch` (`GetServiceVersion`); die uebrigen
Services nicht. Faehigkeiten und unterstuetzte Formate werden dokumentiert, aber in
der ersten Version nicht programmatisch abgefragt.

## Konfiguration

Die versionierte Laufzeit-Konfigurationsvorlage liegt in
`resources/config/carnine.toml`. Im installierten System wird sie als
`/etc/carnine/config.toml` verwendet. Das Debos-Rezept
`resources/debos/raspbian.yaml` bleibt ausschliesslich fuer Image-Aufbau und
Pakete zustaendig.

Die Konfiguration enthaelt (Stand Dezember 2026; die Vorlage erklaert jeden
Wert):

- `[server]`: Socket-Pfad und -Rechte, optional eine TCP-Adresse
- `[media]`: Medienordner, SQLite-Datenbankpfad, unterstuetzte Formate,
  Rescan beim Start (`rescan_on_start`), Resume-Modus, Cover-Cache
- `[audio]`: die Datei fuer die Lautstaerke (`volume_state_path`), die
  Soundkarte per ALSA-Name (`output_card`, #48), der Lautstaerkeregler
  (`mixer_control`, sonst `PCM`), die Kanalzahl (`channels`, 4 oder 6 fuer
  hintere Lautsprecher) und deren Pegel (`rear_percent`)
- `[voice]`: Stimme, Kern fuer die Sprachsynthese, Pegel der Musik unter einer
  Ansage (`music_under_percent`)
- `[logging]`: Log-Verzeichnis und Log-Level
- dazu `[system]`, `[navigation]`, `[power_supply]`, `[camera]`,
  `[reverse_gear]`, `[bluetooth]`, `[display.backlight]`, `[[controls]]` und
  `[exit_password]`

Audio-Backend (cpal ueber ALSA) und Sample-Rate sind nicht konfigurierbar.
Wie die Soundkarte gewaehlt wird und wie AC-3 an einen 5.1-Decoder kommt,
steht in [07 – Audio output](07-deployment.md#audio-output).

Die UI aendert diese Dateien nicht direkt. Installationswerte wie
`output_card`, `channels` und `rear_percent` aendert die Expertenseite ueber
`ConfigService.SaveInstallSettings` (#138): Das Backend prueft die ganze
Konfiguration mit den neuen Werten, schreibt `config.d/99-ui.toml` und
uebernimmt sie beim naechsten Start. Zur Laufzeit wird nichts aus den
TOML-Dateien neu gelesen. Was der Fahrer einstellt (Lautstaerke, Stimme,
Pegel unter der Ansage), speichert der jeweilige Service sofort (SQLite bzw.
die Lautstaerkedatei) und wendet es gleich an.

## USB-Erkennung, Import und Rescan

- Es gibt mehrere Medienquellen beziehungsweise Ordner.
- Der Hauptordner wird spaeter ueber Einstellungen festgelegt.
- USB-Datentraeger werden ueber UDisks2-Ereignisse automatisch erkannt.
- Ein Datentraeger wird nur behandelt, wenn sein Volume-Label ohne
  Beruecksichtigung von Gross-/Kleinschreibung `MUSIK` ist.
- Ist ein passendes Volume noch nicht gemountet, fordert das Backend den Mount
  ueber UDisks2 an. Das Image stellt dafuer `polkitd` und eine auf den Benutzer
  `carnine` begrenzte Mount-Regel bereit.
- Nach erfolgreichem Mount durchsucht das Backend das Volume rekursiv nur nach
  Dateien mit der Endung `.mp3`, ohne Beruecksichtigung der Gross-/Kleinschreibung.
- Das Backend veraendert bei dieser Erkennung weder die Media-Datenbank noch
  das interne Medienverzeichnis.
- Das Backend meldet der UI ueber den Library-Eventstream, dass ein
  `MUSIK`-Volume bereitsteht. Das Event enthaelt mindestens `source_label`,
  `source_path` und `matching_files`.
- Die UI zeigt die Anzahl der gefundenen Dateien an und entscheidet mit einer
  ausdruecklichen Aktion `Uebernehmen`, ob der Import gestartet wird.
- Erst die Import-Aktion kopiert die ausgewaehlten beziehungsweise gefundenen
  MP3-Dateien vom USB-Mount in das interne Medienverzeichnis.
- Nach erfolgreichem Import fordert die UI den vollstaendigen Rescan ueber
  `MediaService.RescanMedia` an.
- Nur dieser UI-gesteuerte Rescan liest Metadaten und aktualisiert die
  SQLite-Media-Datenbank.
- Ein Rescan wird waehrend der Wiedergabe nicht gesperrt (Stand v0.9.3).
- Der Rescan meldet Fortschritt in einem eigenen Bibliotheksstream, je Ordner
  ein Ereignis.
- Dateien im internen Medienverzeichnis werden importiert oder aktualisiert;
  unveraenderte (gleiche Groesse und Aenderungszeit) werden uebersprungen.
- Eine Datei, deren Metadaten sich nicht lesen lassen, wird trotzdem
  aufgenommen, mit dem Dateinamen als Titel; ein frueherer Titel und ein Cover
  bleiben erhalten. Fehler werden je Ordner gemeldet, nicht je Datei.
- Eine geloeschte Datei auf einer erreichbaren Quelle wird als `MISSING`
  markiert.
- `OFFLINE` fuer eine nicht angeschlossene Quelle ist im Schema vorgesehen,
  wird aber nicht gesetzt: USB-Musik wird ins interne Verzeichnis kopiert.
- Eine Playlist darf auch bei einer offline Quelle wiederhergestellt werden.
- Ein einzelner fehlerhafter Eintrag macht den gesamten Rescan nicht ungueltig.

### Verbindlicher Ablauf

1. UDisks2 meldet ein hinzugekommenes oder gemountetes Volume.
2. Das Backend prueft das Label `MUSIK` und mountet das Volume bei Bedarf.
3. Das Backend zaehlt die `.mp3`-Dateien und meldet den Mount sowie die Anzahl
  an die UI.
4. Die UI zeigt die Anzahl und wartet auf die Bestaetigung `Uebernehmen`.
5. Bei Bestaetigung kopiert das Backend die Dateien in das interne
  Medienverzeichnis und meldet Importfortschritt und Ergebnis.
6. Die UI startet danach `RescanMedia`.
7. Der Rescan liest Metadaten und schreibt die Datenbankeintraege.

## Medienmodell

Pflichtdaten eines Media-Eintrags:

- stabile interne Medien-ID, sofern ohne unverhaeltnismaessigen Aufwand
  moeglich
- Titel
- Interpret
- Dateipfad oder URI

Zusaetzlich benoetigt der Player mindestens:

- Dauer in Millisekunden
- Quelle beziehungsweise Source-ID
- Medienstatus

Cover sind umgesetzt (`has_cover_art`, `GetCoverArt`, `[media] cover_cache_dir`).
Weitere Metadaten wie Album, Genre, Jahr, Tracknummer und Discnummer koennen
spaeter ergaenzt werden.

Der initiale Medienstatus unterscheidet:

- `AVAILABLE`: Quelle und Datei sind erreichbar.
- `OFFLINE`: Die Quelle, zum Beispiel ein USB-Datentraeger, ist nicht
  angeschlossen.
- `MISSING`: Die Quelle ist erreichbar, aber die Datei ist nicht mehr da.

Dateien werden beim ersten Import anhand ihrer Quelle und ihres Pfads
wiedererkannt. Eine robuste Erkennung verschobener Dateien ueber Hashes ist
nicht Teil der ersten Version.

## Playlist und Queue

Eine Playlist ist eine dauerhaft unter einem Namen gespeicherte, geordnete
Liste von Playlist-Eintraegen. Ein Titel darf mehrfach in derselben Playlist
vorkommen. Deshalb verweist jeder Playlist-Eintrag separat auf eine Media-ID
und besitzt eine eigene Eintrags-ID.

Es gibt zwei getrennte Konzepte:

- Die gespeicherte Playlist wird in SQLite dauerhaft gehalten.
- Die temporaere Queue existiert fuer die laufende Sitzung.

Eine Queue ohne aktive Playlist ist nach einem Neustart leer (Stand v0.9.4:
ein einzelner Titel kommt mit seiner Stelle wieder, siehe unten). Wird ein einzelner
Titel gestartet, erstellt das Backend daraus eine temporaere Queue mit diesem
Titel.

Beim Laden einer Playlist gilt exakt diese Reihenfolge:

1. aktuelle Wiedergabe stoppen
2. aktuelle Queue loeschen
3. Playlist in die Queue uebernehmen
4. aktive Playlist setzen
5. gespeicherten Titel beziehungsweise Playlist-Eintrag auswaehlen
6. gespeicherte Position auswaehlen
7. Wiedergabe pausiert lassen, ausser `[media] resume_mode` ist `auto-play`

Die Queue wird durch `Stop` nicht veraendert.

## Wiedergabe und Persistenz

Erste Steuerbefehle:

- `Play`
- `Pause`
- `Stop`
- `Next`
- `Previous`

`Stop` beendet die Audioausgabe und setzt den aktuellen Titel an den Anfang.
`Previous` wechselte in der ersten Version immer zum vorherigen Queue-Eintrag.
Stand v0.9.4: Die Taste Zurueck der Oberflaeche ruft ab 3 s Spielzeit
`RestartCurrentTrack` auf, auch beim ersten und bei einem einzelnen Titel.
Darunter ruft sie `Previous`; das wiederholt bei Titel-Wiederholung denselben
Eintrag, springt bei Queue-Wiederholung auf den letzten und geht bei Zufall in
der bisher gespielten Reihenfolge zurueck (#33).

Repeat unterstuetzt:

- aus
- gesamte Queue
- einzelner Titel

Gespeichert werden aktive Playlist, aktueller Playlist-Eintrag, Position,
Repeat und Shuffle. Der Resume-Modus steht in der Konfiguration
(`[media] resume_mode`). Es gibt drei Resume-Modi:

- `restore_paused` (Vorgabe): Playlist wiederherstellen und pausiert stehen bleiben
- `auto-play`: Playlist wiederherstellen und automatisch abspielen
- `start-last-title`: Playlist wiederherstellen und am Anfang des letzten Titels starten

Die Queue ohne aktive Playlist wird nicht dauerhaft gespeichert. Seit v0.9.4
merkt sich der Resume-Zustand aber den Pfad eines einzelnen Titels, der zuletzt
lief; er kommt nach dem Neustart pausiert an seiner Stelle wieder. Ausserdem
hat jede Playlist ihre eigene Stelle (`playlist_resume`, Schema 7, #68):
`PlayPlaylist` beginnt dort, egal was dazwischen lief.

Der Resume-Zustand wird gespeichert, wenn ein Titel startet oder wechselt, wenn
die Queue zu Ende ist, bei Stop, bei einem Seek (`MediaService.Seek`, relativ
zur aktuellen Position, #8), beim Wechsel von Playlist, Repeat oder Shuffle und
beim Beenden (SIGTERM). Ein periodisches Speichern gibt es nicht.

## Ereignisstreams

Es gibt drei getrennte Streams:

### Player-Stream

Liefert beim Oeffnen zuerst einen vollstaendigen Snapshot und danach Updates zu:

- Player-Status
- aktuellem Media-Eintrag
- Playlist und Queue
- Position und Dauer
- Repeat und Shuffle
- Titelwechsel
- Play, Pause und Stop
- Wiedergabefehlern

### Bibliotheksstream

Geplant war:

- Scan gestartet
- Fortschritt
- importierte und aktualisierte Dateien
- entfernte oder fehlende Dateien
- uebersprungene Dateien
- nicht lesbare Dateien mit Fehler
- Scan abgeschlossen oder fehlgeschlagen

Stand v0.9.3 meldet der Stream den Start, je Ordner einen Fortschritt
(gesammelt, nach dem Scan des Ordners), Fehler je Ordner und den Abschluss;
Ereignisse je Datei gibt es nicht. Dazu kommen `LIBRARY_METADATA_TOOL_MISSING`
(ffprobe/ffmpeg fehlt, neuen Clients erneut gemeldet), `LIBRARY_MUSIC_FOUND`
und `LIBRARY_MUSIC_GONE` (USB-Stick) und die `LIBRARY_IMPORT_*`-Ereignisse des
Imports.

Der `MediaService.StreamLibraryEvents`-Stream bleibt fuer verbundene Clients
offen. Ein vollstaendiger Rescan veroeffentlicht dieselben Ereignisse wie sein
direkter `RescanMedia`-Rueckgabestream. `scan_id` unterscheidet parallele
Rescans; ein Client darf bei einem ueberlaufenen Broadcast-Puffer veraltete
Ereignisse verwerfen und auf den naechsten Scan warten.

### Audiostream

Dies ist kein Audio-Datenstrom. Er liefert Status- und Steuerereignisse des
zentralen Audio-Managers. Stand v0.9.4: `AUDIO_READY` oder, ohne Ausgabegeraet,
`AUDIO_OUTPUT_UNAVAILABLE` beim Verbinden; dieser Zustand gilt, bis
`AUDIO_OUTPUT_AVAILABLE` kommt (#56, die UI zeigt so lange einen Hinweis).
`AUDIO_ERROR` wird nicht mehr gesendet. Dazu `AUDIO_SOURCE_STARTED`,
`AUDIO_SOURCE_PAUSE_REQUESTED`, `AUDIO_SOURCE_RESUME_REQUESTED`,
`AUDIO_SOURCE_STOP_REQUESTED`, `AUDIO_SOURCE_REMOVED` und
`AUDIO_DECODER_STOPPED`. `AUDIO_DEVICE_CHANGED` ist definiert, wird aber noch
nicht erzeugt. Urspruenglich geplant waren zum Beispiel:

- `audio_ready` mit Backend und Ausgabegeraet beim Verbinden
- `device_changed` bei einer Aenderung des Ausgabegeraets
- `source_started` und `source_stopped` beim Wechsel der Audioquelle
- `audio_error` bei einem Fehler des Audio-Managers
- Navigationsansage gestartet oder beendet
- Ducking gestartet oder beendet
- Musik pausiert oder fortgesetzt
- Audiofehler

## Audio-Manager und Unterbrechungen

Der zentrale Audio-Manager sitzt im Backend. Media, Navigation und andere
Backend-Komponenten sprechen ihn an. Die Ansagen kommen nicht ueber den
`AudioService`, sondern ueber den `NavigationService` (`PrepareAnnouncements`,
`Announce`): Die Kartenbibliothek sagt, was wann gesprochen wird, das Backend
macht daraus Sprache und spielt sie als eigene Quelle.

Entschieden ist **Musik leiser machen**, nicht pausieren: Waehrend einer
Ansage geht die Musik (oder das Handy) auf `music_under_percent` (Optionen,
sonst `[voice] music_under_percent`); eine neue Ansage blendet die alte aus
(#234). Mit vier Kanaelen laeuft die Ansage nur vorne, und nur dort wird die
Musik leiser. Der fruehere Schalter `navigation_interrupt` wurde nie
ausgewertet und am 2026-10-10 entfernt.

Das Waveshare 7inch HDMI LCD (H) besitzt zwei Audioausgaenge fuer Kopfhoerer
und Lautsprecher; jeder Lautsprecherkanal verfuegt ueber einen 2,6-W-PA-
Verstaerker. Die Lautstaerke wird nicht durch den MediaService verwaltet,
sondern durch `AudioService.GetVolume`/`SetVolume`: Das Backend regelt mit
`amixer -M` den Regler `PCM` (oder `[audio] mixer_control`) auf der Karte aus
`[audio] output_card`, sonst auf ALSA-Karte 0 (hoergerechte Prozent, #65; auf
WSL ueber `pactl`) und merkt sich den Wert in `[audio] volume_state_path`.
Ohne gespeicherten Wert startet es mit 50 %. Getrennte Lautstaerkegruppen und die vollstaendige
Audio-System-Policy kommen spaeter.

## FFmpeg- und Audio-Entscheidung

FFmpeg ist die bevorzugte erste Decoder-Richtung. Die WSL2-Pruefung auf Ubuntu
24.04 war erfolgreich:

- WSLg stellt PulseAudio ueber `unix:/mnt/wslg/PulseServer` bereit.
- Der Default-Sink ist `RDPSink`.
- MP3, FLAC und OGG wurden mit FFmpeg dekodiert.
- Die Repository-MP3 wurde ueber FFmpeg und `paplay` hoerbar abgespielt.
- WSL bietet kein physisches ALSA-Zielgeraet; Raspberry-Pi-Ausgabe ist daher
  noch nicht validiert.

Die erste Implementierung soll einen externen FFmpeg-Prozess als austauschbaren
Decoder-Adapter pruefen. Der `PlaybackManager` soll die konkrete Decoder-
Technik nicht kennen. Eine direkte FFmpeg-Library-Integration bleibt als
zweite Variante moeglich.

**Entschieden (Stand v0.9.3):** Produktiv laeuft der externe FFmpeg-Prozess
(`ExternalPcmSource` in `audio_source.rs`) hinter `AudioEngine`/`Playback`; die
Rolle des `PlaybackManager` hat `MediaPlayer`. Die Library-Variante bleibt
hinter dem Cargo-Feature `direct-ffmpeg-library-spike`.

Der isolierte Rust-Spike unterstuetzt inzwischen die Prozessbefehle `play`,
`pause` und `stop`. `pause` und `play` halten FFmpeg und `paplay` gemeinsam an
beziehungsweise setzen sie fort. `stop` beendet beide Prozesse kontrolliert.
Diese Signale sind nur ein Spike-Mechanismus; die produktive Media-API muss
spaeter einen eigenen Player-Zustand und eine belastbare Audio-Engine-
Abstraktion verwenden.

Verglichen werden:

- Startzeit bis zum ersten Ton
- CPU- und Speicherverbrauch
- Play, Pause, Stop und Prozessende
- Position und Titelwechsel
- Fehler bei fehlenden oder beschaedigten Dateien
- langfristige Stabilitaet
- Debian-Paketierung und ARM64-Portierbarkeit
- Erweiterbarkeit fuer Ducking und spaetere SoundCurve

Die gemeinsame Audioausgabe bleibt bei beiden Varianten gleich. Die
Entscheidung wird vor der Raspberry-Pi-Implementierung dokumentiert.

## Repository-Testmedium

Die Datei `resources/musik/1-Here We Go Now (Single Edit).mp3` ist als
Testmedium im Repository vorhanden. Laut bestaetigter Freigabe der Band darf
sie mit dem Repository verbreitet werden.

Bekannte Metadaten:

- Titel: `Here We Go Now (Single Edit)`
- Interpret: `Kensington Road`
- Album: `Here We Go Now`
- Format: MP3, 128 kbit/s, 44.1 kHz
- Dauer: ungefaehr 175 Sekunden

## Implementierungsreihenfolge

1. WSL-FFmpeg- und PulseAudio-Spike abschliessen.
2. Externen FFmpeg-Prozess in einem kleinen Rust-Testprogramm kapseln.
3. PCM-Ausgabe, Play, Pause, Stop, Prozessfehler und Titelende testen.
4. Direkte FFmpeg-Library-Variante als isolierten Vergleich pruefen.
5. Decoder-Entscheidung und Debian-Paketierung dokumentieren.
6. Proto-Vertrag in `src/proto/carnine.proto` entwerfen und bestaetigen.
7. Rust- und Dart-Stubs neu generieren.
8. AudioEngine-Abstraktion und austauschbaren Audioausgabe-Adapter implementieren.
9. MediaService mit Player-Steuerung und Player-Zustand implementieren.
10. AudioService mit Mock-Audio-Manager und Ereignisstream implementieren.
11. SQLite-Schema und Migrationen implementieren.
12. Media-Rescan, Suche, Playlist, Queue und Resume integrieren.
13. Debian-/Debos-Integration und anschliessend Raspberry-Pi-Test durchfuehren.

### Frueherer Arbeitsabschnitt

Dieser Abschnitt beschreibt einen frueheren Stand; die Schritte oben sind
inzwischen alle erledigt. Die vollstaendige RPC-Liste steht in
`src/proto/carnine.proto`.

Die erste MediaService-Vertikalscheibe ohne Flutter ist umgesetzt. Der
Backend-Fokus lag damals auf Resume-Persistenz und echten Ereignisstreams:

- `AudioEngine` bleibt die technische Austauschgrenze.
- `MediaPlayer` kapselt Player-Befehle und Zustand.
- `MediaService` stellt Version, Play, Pause, Stop, Next, Previous, PlayPlaylist,
  Suche, Rescan und Playlist-RPCs ueber den typisierten gRPC-Vertrag bereit.
- Der Rust-Service ist mit dem Testclient und auf dem Raspberry Pi validiert.
- Der Flutter-Auftrag fuer die UI ist in GitHub Issue #6 beschrieben.

## Aktueller Stand

Erledigt:

- fachliche Anforderungen fuer die erste Version abgestimmt
- ADR-016 erstellt
- Runtime-Ablauf dokumentiert
- Media-Todos und zurueckgestellte Funktionen dokumentiert
- WSLg-PulseAudio-Endpunkt bestaetigt
- MP3-, FLAC- und OGG-Dekodierung bestaetigt
- Repository-MP3 erfolgreich ueber FFmpeg abgespielt
- FFmpeg-Dekodierung ohne Audioausgabe isoliert bestaetigt
- dekodierte PCM-WAV ueber `paplay` isoliert bestaetigt
- FFmpeg direkt zum WSLg-PulseAudio-Sink isoliert bestaetigt
- ein 60-Sekunden-Test ohne Rust ueber FFmpeg direkt zu WSLg/PulseAudio zeigte
  ebenfalls deutlich hoerbare Aussetzer
- direkte `ffmpeg-next`-Library-Dekodierung als isoliertes Rust-Example
- direkte Library-PCM-Ausgabe unabhaengig mit FFmpeg validiert
- typisierten ConfigService-Vertrag und Backend-RPCs implementiert
- Laufzeitkonfiguration beim Lesen und Schreiben validiert
- atomare TOML-Aktualisierung mit Neustart-Hinweis implementiert
- versioniertes SQLite-Schema fuer Quellen, Medien, Playlists und Resume-Zustand
- Rescan liest Titel, Interpret und Dauer ueber `ffprobe` und speichert sie in SQLite
- persistente Playlist-Eintraege und Resume-Zustand koennen gespeichert und geladen werden
- Playlist-Erstellung, Eintraege und geordnetes Laden sind ueber MediaService-RPCs erreichbar
- gespeicherte Playlists koennen ueber `PlayPlaylist` in die temporaere Player-Queue geladen werden
- typisierte Medienmodell-IDs im Proto-Vertrag definiert
- MediaService mit Play, Pause, Stop, Resume und Player-Status implementiert
- Resume-Zustand mit Playlist, Queue und Wiedergabeposition integriert
- echte Player-Live-Events ueber einen Broadcast-Kanal implementiert
- Bibliotheks- und Audio-Ereignisstreams vervollstaendigt
- Stop-Fade und graceful `SIGTERM`-Beendigung auf dem Raspberry Pi validiert
- Debian-/Debos-Audioabhaengigkeiten und ARM64-Paketierung validiert
- vollstaendigen Linux-Build fuer Backend, Paket und Flutter-Bundle validiert
- lokale Entwicklerstarts mit schreibbaren Pfaden und WSLg-PulseAudio dokumentiert
- FLAC-Wiedergabe auf dem Raspberry Pi von 44,1 bis 192 kHz und mit 5.1-Quelle
  validiert (siehe "FLAC auf dem Pi")

Noch offen:

- vollstaendiger Vergleich externer Prozess gegen FFmpeg-Library fuer Live-
  Ausgabe, Pause/Resume und Langzeitverhalten; der reine Decoder-Vergleich ist
  abgeschlossen
- ~~Rust-PCM-Pipe und Prozess-Signalsteuerung auf Audioaussetzer und
  Pause-Latenz untersuchen~~ — am 2026-09-23 geschlossen. Nachdem der
  Decoderthread nicht mehr auf dem vollen Ringpuffer spinnt (siehe
  "Der Decoderthread hat einen Kern verbrannt"), sind auf der Zielhardware
  weder Aussetzer noch eine traege Pause aufgefallen. **Nach Gehoer
  geschlossen, nicht gemessen** — bei erneutem Auftreten wieder oeffnen und
  dann mit `resources/debos/debug-pi-audio.sh` gegenmessen
- WSLg/PulseAudio-Ausgabe bleibt fuer subjektive Audioqualitaet eine bekannte
  Testeinschraenkung; lokale Starts gehen ueber das ALSA-Default-Geraet von
  cpal, das WSLg an PulseAudio weiterreicht (`run_wsl.sh`, siehe
  `07-deployment.md` 3.4), der Raspberry Pi direkt ueber ALSA
- vollstaendig gepufferte Audioausgabe als spaetere Referenzimplementierung
  pruefen (das frueher hier vermutete Knacken am Ende von `stop` ist geklaert,
  siehe unten)
- konkrete Laufzeituebernahme aenderbarer Audio- und Medienkonfiguration ohne
  Neustart
- ~~`Play` mit Pfad setzt eine bereits geladene, auch pausierte Wiedergabe fort
  und ignoriert den neuen Pfad~~ — behoben: `Play` mit Pfad spielt die Datei
  von vorn als Queue mit einem Titel, auch ueber einen laufenden Titel
- ~~`GetPlayerState` meldet waehrend der Wiedergabe `duration_ms=0`~~ — behoben:
  die Dauer kommt aus der Bibliothek (`set_duration_lookup`)

## Audio-Regressionsmessungen

Zwei Befunde vom 2026-09-22 auf dem Test-Pi. Beide waren lange unklar, beide
sind jetzt gemessen statt vermutet - und beide bekommen eine feste Pruefung,
damit sie nicht erneut unbemerkt zurueckkommen.

### Der Plopp kommt von der HDMI-Senke, nicht aus dem Backend

Der lange gesuchte Plopp entsteht **beim Schliessen des HDMI-PCM-Streams**,
nicht beim Oeffnen und nicht beim `stop`-Kommando. Belege:

- Ueber einen vollstaendigen `stop` bleibt `trigger_time` konstant und `hw_ptr`
  laeuft lueckenlos monoton: kein XRUN, kein Recover, kein Stream-Neustart.
- Der Plopp tritt mit reinem
  `aplay -D plughw:CARD=vc4hdmi0,DEV=0 -f S16_LE -c 2 /dev/zero` auf, also
  **ohne Backend-Code und bei digitaler Stille**. Es ist kein Signalsprung und
  kein Fade-Problem.
- Er tritt bei **44100 Hz und 48000 Hz gleichermassen** auf; beide Raten laufen
  nativ auf der Hardware. Die frueher vermutete Ursache "das Display will
  48 kHz" ist damit widerlegt. Das Display (LEN L1950wD) meldet per ELD
  `sad0_rates 32000 44100 48000`.

Ursache: Solange der Stream offen ist, sendet der Pi einen gueltigen
IEC958-Traeger. Beim Schliessen reisst der schlagartig ab, die Senke verliert
den Lock, ihr DAC springt auf Ruhepegel. Beim Oeffnen bleibt sie waehrend des
Locks gemutet - deshalb ploppt nur die eine Richtung.

Die naheliegende Gegenmassnahme, den Stream durch einen zweiten Prozess offen
zu halten, **geht auf dieser Hardware nicht**: `dmix` scheitert an
`requested or auto-format is not available`, weil der vc4-Treiber nur
`IEC958_SUBFRAME_LE` akzeptiert und `dmix` lineares PCM braucht. `vc4hdmi0`
hat zudem nur ein Subdevice ohne Hardware-Mixing. Verbleibende Wege, falls der
Plopp jemals stoeren sollte: `snd-aloop` mit `alsaloop` als Dauerbruecke, ein
dauerhafter PipeWire-/PulseAudio-Daemon, oder akzeptieren - im Betrieb ist er
praktisch nur beim Herunterfahren und bei jedem Deployment hoerbar.

Gegenprobe vom 2026-10-13 auf jeep-pi: Mit dem 5.1-HDMI-Splitter und der
Einstellung der Variante `hdmi-ac3` (von Hand eingerichtet) ploppt nichts mehr. Dort laeuft der AC-3-Strom
ununterbrochen (Pause ist Stille im Strom), der Decoder des Splitters verliert
den Lock nie. Das passt zum Befund oben: Der Plopp ist eine Eigenschaft der
Senke (des Waveshare-Panels), nicht des Pi
([07 – Deployment, "Four speakers over AC-3"](07-deployment.md#four-speakers-over-ac-3-hdmi-ac3)).

### Der Decoderthread hat einen Kern verbrannt

Gemessen auf dem Pi waehrend normaler Wiedergabe: **99,9 % CPU** auf dem
Decoderthread, 10,8 s CPU-Zeit in 11 s Spielzeit. Ursache war ein
`while producer.try_push(value).is_err() { thread::yield_now() }` in
`audio_source.rs`. Da der Ringpuffer zwei Sekunden fasst und FFmpeg weit
schneller als Echtzeit dekodiert, ist "Ring voll" der Normalzustand - der Spin
lief also praktisch ununterbrochen, bei Pause ebenfalls. Auf dem Pi gegen-
gemessen: derselbe Thread liegt mit dem Fix bei 0,7 % statt 99,9 %. Auf dem Pi steht er
damit in direkter Konkurrenz zum cpal-Callback, der als gewoehnlicher
`SCHED_OTHER`-Thread mit 25 ms Deadline laeuft (`Max realtime priority: 0`,
kein RtKit installiert, und cpal 0.16 kennt das Feature `audio_thread_priority`
gar nicht). Behoben durch blockweises `push_slice` mit kurzem Schlafen statt
Spinnen.

### Was automatisch geprueft wird

`decoder_sleeps_instead_of_spinning_while_the_ring_is_full` in
`src/audio_source.rs` laeuft bei jedem `cargo test`. Der Test misst die
**CPU-Zeit des Decoderthreads selbst** ueber `CLOCK_THREAD_CPUTIME_ID`,
waehrend der Ring voll ist und niemand ihn leert. Wall-Clock-Zeit kann einen
schlafenden nicht von einem spinnenden Thread unterscheiden, Thread-CPU-Zeit
schon. Gegen den alten Code meldet der Test 100,02 % und schlaegt fehl; mit
dem Fix liegt er nahe null.

### Was auf dem Pi regelmaessig nachgemessen wird

Nach jedem Audio-Eingriff und vor jedem Release auf der echten Hardware
pruefen - `resources/debos/debug-pi-audio.sh` gibt beides mit aus:

- **CPU pro Thread waehrend der Wiedergabe.** Kein Thread des Backends darf
  dauerhaft nennenswert CPU ziehen; der cpal-Callback liegt im niedrigen
  einstelligen Prozentbereich.
- **PCM-Status ueber einen Stop hinweg.** `trigger_time` muss konstant bleiben
  und `hw_ptr` monoton weiterlaufen. Springt eines von beiden, wurde der Stream
  neu aufgesetzt - das ist ein XRUN und der ist sonst unsichtbar, weil cpal
  `EPIPE` still behandelt und den Error-Callback nicht ruft.

## FLAC auf dem Pi

Am 2026-09-25 auf dem Test-Pi mit externem Verstaerker am Display geprueft.
Die Testdateien liegen dort unter `/var/lib/carnine/media/Flac-Test/`; alle
vier wurden beim Rescan mit Titel, Interpret, Dauer und Cover erkannt, auch das
in die Datei eingebettete Cover.

| Datei | Format | Ergebnis | CPU frei |
|---|---|---|---|
| `I-Robot-441.flac` | 44,1 kHz, Stereo, 24 Bit | laeuft | ~94 % |
| `I-Robot-48k.flac` | 48 kHz, Stereo, 24 Bit | laeuft | ~96 % |
| `1 - I Robot.flac` | 192 kHz, Stereo, 24 Bit, eingebettetes Cover | laeuft | ~89 % |
| `04 - Kraftwerk - Numbers.flac` | 88,2 kHz, 5.1, 24 Bit | laeuft | ~93 % |

Nach Gehoer akustisch einwandfrei, im Log weder Warnungen noch Fehler. Das
Backend startet FFmpeg mit `-ac 2` und als `-ar` mit der Standardrate des
cpal-Ausgabegeraets; jede Quelle wird also auf diese Rate und Stereo
gewandelt; der 5.1-Downmix bezieht den Center mit ein. Die
FLACs klingen leiser als die MP3s der Bibliothek. Das ist unter Windows
genauso: hochaufloesende Aufnahmen sind meist mit mehr Dynamik gemastert, und
der Downmix senkt den Pegel zusaetzlich ab. Fuer die Messe kein Thema; falls es
spaeter stoert, ist ReplayGain oder Lautheitsangleichung der Weg.

Mehrkanalausgabe (5.1) ist als Idee in `17-ideas-roadmap.md` festgehalten.
Dafuer muessten Kanalzahl und Kanal-Layout von FFmpeg bis zur cpal-Ausgabe
durchgereicht werden. Das ist auch die Voraussetzung dafuer,
Navigationsansagen nur auf die vorderen Lautsprecher zu legen. Hardware-Wege:
HDMI (bis 8 Kanaele LPCM) ueber einen Audio-Extractor, eine
USB-Mehrkanal-Soundkarte oder ein Car-DSP mit Mehrkanaleingang. S/PDIF
traegt nur Stereo-PCM.
