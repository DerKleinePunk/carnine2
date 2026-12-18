# Optionen

[← Inhalt](README.md)

Vier Kacheln; der Pfeil oben links in jeder Unterseite führt zurück zur
Übersicht.

![Optionen: vier Kacheln Karteneinstellungen, Darstellung & Sprache, Geräte, System](bilder/optionen.png)

Alle vier Kacheln und die Köpfe ihrer Seiten stehen im Blau (Cyan) der übrigen
Oberfläche (#310).

| Kachel | Inhalt |
|---|---|
| **Karteneinstellungen** | zwei Reiter: **Ansagen** (Sprachansagen der Navigation) und **Karte** (Verkehrsmeldungen, Spuranzeige, Fahrt aufzeichnen, Zoom beim Folgen) |
| **Darstellung & Sprache** | zwei Reiter: **Darstellung** (noch leer) und **Sprache** (Anzeigesprache wählen) |
| **Geräte** | **Kamera**, **Display** (Helligkeit) und **Bluetooth** (Handy koppeln) einstellen; Audio-Ausgang und Netzteil als Vorschau |
| **System** | Logs, Updates, Passwort ändern, Experten (Einbau-Werte), Neustart, Beenden, Lizenzen, Version |

## Karteneinstellungen

Oben zwei Reiter: **Ansagen** und **Karte**. Die Seite öffnet auf **Ansagen**.

![Karteneinstellungen, Reiter Ansagen: Schalter Sprachansagen und Spurhinweise ansagen an, Ansage testen, Regler Lautstärke der Ansagen 100 % und Musik während einer Ansage 30 % mit Hinweis](bilder/optionen-ansagen.png)

**Ansagen** stellt die gesprochenen Abbiegehinweise der Navigation ein
([Karten, Sprachansagen](karte.md#sprachansagen)). Jede Änderung gilt sofort und
bleibt über Neustarts erhalten, das Backend speichert sie.

- **Sprachansagen:** Die ganze Karte antippen schaltet die Ansagen an oder aus.
- **Spurhinweise ansagen** (#256), direkt darunter: Sagt nach der
  Vorankündigung vor Ausfahrten und Abzweigen, welche Spuren richtig sind,
  z. B. „Die rechten zwei Spuren benutzen.“ Die ganze Karte antippen schaltet
  um, ab Werk an. Gilt ab der nächsten Routenberechnung (die Route des
  Replays folgt sofort). Ausgegraut bei ausgeschalteten Ansagen; die Wahl bleibt
  dabei erhalten.
- **Lautstärke der Ansagen** (0 bis 100 %): Den Griff ziehen, gesendet wird beim
  Loslassen. Die Stufen sind 5 %.
- **Musik während einer Ansage** (0 bis 100 %): Wie laut die Musik bleibt,
  solange gesprochen wird. Bei **0 %** hält die Musik an und läuft danach an
  derselben Stelle weiter, bei **100 %** bleibt sie gleich laut. Ab Werk 30 %.
- **Ansage testen** spricht den Satz „In 300 Metern rechts abbiegen.“, damit man
  Lautstärke und Musik gleich hört. Der Satz ist immer deutsch, weil die Stimme
  deutsch ist. Beim ersten Mal braucht das Gerät ein paar Sekunden, um ihn zu
  sprechen. Ausgegraut bei ausgeschalteten Ansagen.
- **Keine Stimme installiert:** Fehlt das Sprachpaket `carnine-voice` (z. B. in
  WSL), steht das statt der Erklärung auf der Karte, und nichts auf der Seite
  lässt sich ändern.
- Ist das Backend nicht erreichbar, steht „Die Verbindung zum Backend wurde
  unterbrochen …“ mit **Erneut versuchen**. Schlägt eine Änderung fehl, erscheint
  kurz „Befehl fehlgeschlagen“, und der Regler springt auf den gespeicherten Wert.

Die Ansagen gibt es nur, wenn die Oberfläche auf Deutsch steht, die Einstellungen
selbst sind in jeder Sprache bedienbar.

![Karteneinstellungen, Reiter Karte, oberer Teil: Schalter Verkehrsmeldungen (Internet) aus, darunter Spuranzeige mit den Knöpfen Klein in der Abbiegekarte (gewählt) und Groß über der Karte](bilder/optionen-karte.png)

**Karte** hat vier Blöcke untereinander; passen sie nicht auf den Schirm,
lässt sich die Seite schieben.

**Verkehrsmeldungen (Internet)** (#179): ein Schalter, ab Werk **aus**. Ist er
an und gibt es eine Route, holt CarNine alle 5 Minuten Staus, Sperrungen und
Baustellen von der Autobahn GmbH, ohne Konto. Das ist der einzige Teil von
CarNine, der dann eine Anfrage aus dem Auto schickt; ist der Schalter aus,
geht nichts hinaus. Was auf der Karte erscheint, steht unter
[Karten, Verkehr auf der Route](karte.md#verkehr-auf-der-route). Die Wahl
bleibt über Neustarts erhalten. Schlägt das Speichern fehl, springt der
Schalter zurück und kurz steht „Befehl fehlgeschlagen“.

**Spuranzeige** (#305): wie und ab wann vor einer Ausfahrt oder Abzweigung die
Fahrspuren auf der Karte stehen (siehe
[Karten, Während der Fahrt](karte.md#während-der-fahrt)). Zwei Reihen Knöpfe:

- **Darstellung:** **Klein in der Abbiegekarte** (ab Werk) oder **Groß über
  der Karte**. Groß stehen die Spuren mittig unter dem Suchfeld, deutlich
  größer; die Abbiegekarte bleibt dann ohne Spuren. Steht dort gerade ein
  Hinweis (z. B. „Route wird berechnet …“), rutschen die Spuren darunter.
- **Spuren ab:** **500 m**, **1 km** oder **2 km** (ab Werk) vor dem
  Manöver. Auf der Autobahn sind 500 m bei 120 km/h etwa 15 Sekunden.

Jede Wahl gilt sofort auf der Karte, auch mitten in einer Route, und das
Backend merkt sie sich über Neustarts hinweg. Schlägt das Speichern fehl,
springt die Wahl zurück und kurz steht „Befehl fehlgeschlagen“.

![Karteneinstellungen, Reiter Karte, nach unten geschoben: Schalter Fahrt aufzeichnen grau mit „Kein Aufzeichnungsordner eingerichtet.“, darunter Regler Zoom beim Folgen mit den Stufen 14 (weit) bis 17 (nah), auf 16](bilder/optionen-karte-zoom.png)

**Fahrt aufzeichnen** (#35): ein Schalter, der die GPS-Positionen der Fahrt in
eine Datei schreibt, zum Nachfahren oder Auswerten. Darunter steht, was gerade
passiert: „Schreibt in &lt;Datei&gt;“ oder „Es wird nichts geschrieben.“ Nur eine
GPS-Maus schreibt; im Replay oder ohne Position entsteht keine Datei, auch wenn
der Schalter an ist. Im Replay steht dann „Im Replay wird nichts aufgezeichnet,
nur mit GPS-Empfänger.“ Ohne Aufzeichnungsordner im Backend
(`navigation.track_directory`) ist der Schalter grau mit „Kein
Aufzeichnungsordner eingerichtet.“ Die Wahl merkt sich das Backend. Solange in
eine Datei geschrieben wird, steht auf der Karte oben rechts ein kleines rotes
**REC**.

**Zoom beim Folgen** stellt ein, wie nah die Karte ist, wenn sie dem Auto
folgt. Ein Regler mit den Stufen **14 bis 17** (14 weit, 17 nah). Ab Werk gilt **16**. Die Karte
geht beim Loslassen sofort auf die neue Stufe, und das Backend merkt sie sich
über Neustarts hinweg. Schlägt das Speichern fehl, springt die Karte zurück und
kurz steht „Befehl fehlgeschlagen“. Mehr zum Folgen steht unter
[Karten, Zoom beim Folgen](karte.md#karte-bewegen).

## Darstellung & Sprache

Die Seite öffnet auf **Sprache**, dem Teil, der heute funktioniert. Der Reiter **Darstellung** ist noch
leer („Darstellung vorbereitet“); dort kommen später Farben und Schrift hin.
Wer die Seite verlässt und wieder öffnet, landet wieder auf **Sprache**.

### Sprache

![Darstellung & Sprache: Reiter Darstellung und Sprache, oben die aktive Sprache, darunter die Sprachen als Kacheln mit Flagge](bilder/optionen-sprache.png)

- Oben die aktive Sprache mit Flagge, darunter alle 15 Sprachen (Chinesisch,
  Dänisch, Deutsch, Englisch, Französisch, Italienisch, Japanisch,
  Niederländisch, Polnisch, Portugiesisch, Schwedisch, Spanisch, Tschechisch,
  Türkisch, Ungarisch).
- Antippen stellt sofort um, ohne Neustart. Die Liste ist nach dem Namen in der
  aktuellen Sprache sortiert, ihre Reihenfolge ändert sich also beim Umschalten.
  Umlaute sortiert sie dabei noch falsch ein: „Deutsch“ steht vor „Dänisch“, so
  auch im Bild (#92).
- Die Wahl wird gespeichert und gilt auch nach einem Neustart, ebenso für die
  Fahranweisungen der Navigation (#30). Ist das Backend beim Start noch nicht
  bereit, holt die Oberfläche die Sprache nach; wer in der Zwischenzeit selbst
  eine Sprache wählt, behält seine Wahl.

## Geräte

![Geräte: Zeilen Kamera (mit Pfeil), Display (ausgegraut, ohne Pfeil) mit dem Hinweis „Dieses Display hat keine Helligkeitsregelung“, Audio-Ausgang (ausgegraut), Bluetooth (mit Pfeil) und Netzteil (ausgegraut)](bilder/optionen-geraete.png)

Die Seite zeigt fünf Geräte-Bereiche. Jede Zeile hat ein Symbol, einen Namen
und eine Kurzbeschreibung. **Kamera**, **Display** und **Bluetooth** haben
eine Seite; sie haben einen Pfeil und lassen sich antippen, Display nur, wenn
das Display eine Helligkeitsregelung hat (siehe [Display](#display)). Die anderen zwei
sind eine **Vorschau**: ausgegraut, ohne Pfeil, **nicht antippbar**.

| Zeile | Inhalt |
|---|---|
| **Kamera** | Gerät, Videonorm, Eingang und Bildbreite (siehe unten) |
| **Display** | Helligkeit des Displays (siehe unten) |
| **Audio-Ausgang** | HDMI, Kopfhörerbuchse ([Klinke](begriffe.md)) oder USB-Soundkarte; bis 0.22.0 am Gerät, danach auf der Seite [Experten](#experten) (#207) |
| **Bluetooth** | Handy koppeln und Musik vom Handy hören (siehe unten, #284) |
| **Netzteil** | später: Zündung, Spannung und Service-Modus (#36) |

Den Ton-Ausgang stellt man auf der Seite **Experten** um
(oder am Gerät, siehe [Ton über die Klinke](ton-klinke.md)). Ohne erreichbares Backend sind die
Zeilen Kamera, Display und Bluetooth auch nur eine Vorschau.

### Kamera

![Kamera-Einstellungen: links die USB-Kamera „USB PHY 2.0: USB CAMERA“ (/dev/video0) ausgewählt, rechts Videonorm, Eingang und Bildbreite ausgegraut, unten Kamerabild ansehen](bilder/optionen-kamera.png)

Der Pfeil oben links führt zurück zu **Geräte**. Die Seite hat zwei Spalten:

- **Links: GERÄT.** Die Videogeräte, die das Backend sieht (Name und Pfad, z. B.
  „USB PHY 2.0: USB CAMERA“, `/dev/video1`). Das eingestellte hat einen
  gefüllten Kreis. Ein gespeichertes Gerät, das nicht angeschlossen ist, bleibt
  mit dem Hinweis „Kamera nicht angeschlossen“ in der Liste. Ein fester Name
  unter `/dev/v4l/by-id/` (siehe [Kamera](kamera.md)) steht ohne diesen Hinweis
  da: Die Liste kennt nur `/dev/video<n>`, die Seite kann also nicht sagen, ob
  die Kamera dran ist. Sieht das Backend
  kein Gerät, steht „Keine Kamera gefunden“, und das gespeicherte Gerät bleibt
  darunter sichtbar.
- **Rechts:** **VIDEONORM** (NTSC oder PAL), **EINGANG** (0, 1, 2, 3 oder
  S-Video; 0 bis 3 sind Composite, S-Video ist der Eingang 4) und
  **BILDBREITE** (360 oder 720). Ist über die Konfiguration ein anderer Eingang
  gespeichert, steht er als weiterer Knopf dabei.
- **Jede Auswahl wird sofort gespeichert**, es gibt keinen Speichern-Knopf.
  Schlägt es fehl, bleibt der alte Wert stehen und „Befehl fehlgeschlagen“
  erscheint kurz. Solange gespeichert wird, reagieren die Knöpfe nicht.
- **Bei einer USB-Kamera** sind Norm, Eingang und Bildbreite ausgegraut, mit dem
  Hinweis, dass sie nur für analoge Kameras am USB-Adapter gelten. Ausgegraut wird nur bei einem
  Gerät mit dem Treiber `uvcvideo`; ist der Treiber unbekannt, bleiben die Felder
  bedienbar.
- **Bildbreite 720** ist schärfer, liefert aber nur etwa 10 Bilder pro Sekunde
  (Hinweis unter der Auswahl).
- Unten links: „Gilt ab dem nächsten Öffnen der Seite Kamera.“ und der Knopf
  **Kamerabild ansehen**, der zur Seite [Kamera](kamera.md) springt, um die
  Änderung zu sehen.
- Ist das Backend nicht erreichbar, steht „Die Verbindung zum Backend wurde
  unterbrochen …“ mit **Erneut versuchen**.

### Bluetooth

**Geräte → Bluetooth** (#284) koppelt ein Handy, dessen Musik dann über
CarNine läuft (#225, siehe [Medien](medien.md#musik-vom-handy)):

![Bluetooth: Schalter Bluetooth an, darunter der Knopf Handy koppeln und unter „Gekoppelte Handys (1/5)“ ein Handy mit Entfernen](bilder/optionen-bluetooth.png)

- **Bluetooth** oben schaltet es ein oder aus; ab Werk **aus**. Die Wahl
  bleibt über Neustarts erhalten. Ohne Bluetooth-Adapter ist der Schalter grau
  mit „Kein Bluetooth-Adapter gefunden.“
- **Handy koppeln** öffnet ein Fenster von **2 Minuten** (Countdown im
  Dialog). Am Handy in den Bluetooth-Einstellungen das Gerät wählen, dessen
  Name mit „carnine“ beginnt (ab Werk genau „carnine“). Stehen zwei CarNine
  nebeneinander, bekommt eines einen eigenen Namen, siehe
  [Bluetooth-Name](nach-der-installation.md#bluetooth-name).
- Dann steht ein **sechsstelliger Code** groß im Dialog, z. B. „530 525“.
  Zeigt das Handy denselben, **Code stimmt** antippen und am Handy ebenfalls
  bestätigen; danach steht „Gekoppelt: &lt;Name&gt;“. **Abbrechen** lehnt den Code
  ab.

  ![Dialog „Handy koppeln“ über der Bluetooth-Seite: oben der Name des Handys (unkenntlich gemacht), groß der Code 023 829, „Zeigt das Handy denselben Code?“, noch 1:18, Abbrechen und Code stimmt](bilder/optionen-bluetooth-code.png)
- Läuft die Zeit ab oder bricht das Handy ab, steht „Koppeln fehlgeschlagen.“
  mit dem Grund und **Noch einmal**. Lief die Zeit ab, ohne dass ein Code kam,
  steht darunter: „War das Handy schon einmal gekoppelt? Dann entkoppeln Sie
  CarNine zuerst am Handy.“ (#324)
- Darunter die **gekoppelten Handys** (höchstens 5); das verbundene trägt
  „Verbunden“. **Entfernen** fragt nach. Es löscht die Kopplung nur in
  CarNine: Am Handy muss CarNine danach ebenfalls entkoppelt werden
  (Bluetooth-Einstellungen → „carnine“ → Entkoppeln). Sonst versucht das Handy
  es weiter mit dem alten Schlüssel, und ein neues Koppeln bekommt keinen Code
  (#324). Bei 5 Handys ist **Handy koppeln** grau, bis eines entfernt ist.
- Solange ein Handy verbunden ist, steht in der Kopfleiste oben rechts ein
  kleines Bluetooth-Symbol.

### Display

Die Helligkeit des Display-Hintergrunds, 0 bis 100 %. Die Zeile **Display**
lässt sich nur antippen, wenn das Display dafür **umgebaut** ist (Waveshare 7H:
ein Widerstand entfernt, das Pad an GPIO 19) und im Backend `[display.backlight]`
eingerichtet ist ([Konfiguration](../07-deployment.md)). Sonst ist die Zeile
ausgegraut und sagt „Dieses Display hat keine Helligkeitsregelung“.

- Ein Regler mit großem Griff, in Schritten von 5 %. Das Display folgt dem
  Griff **schon beim Ziehen** (etwa alle 150 ms) und noch einmal beim Loslassen.
  Der Wert steht groß daneben, darunter die Enden „dunkel“ und „hell“.
- **0 %** ist die dunkelste Stufe, die das Backend erlaubt (Vorgabe 10 %
  Tastgrad), nie schwarz. Das steht auch als Hinweis unter dem Regler. So kann
  man das Display nicht versehentlich unlesbar machen.
- Der Wert bleibt über Neustarts erhalten, das Backend speichert ihn. Ohne
  gespeicherten Wert ist es 100 %.
- Ist das Display umgebaut, aber der PWM-Kanal gerade nicht ansprechbar
  (Overlay oder Chip fehlen), ist der Regler ausgegraut und es steht „Die
  Helligkeit lässt sich gerade nicht ändern.“
- Schlägt eine Änderung fehl, springt der Regler auf den gespeicherten Wert
  zurück, und kurz steht „Befehl fehlgeschlagen“.

## System

![System: Wartung mit vier Kacheln (Logansicht, Updates, Passwort ändern, Experten) und Oberfläche mit vier (Neustart, Beenden, Lizenzen, Version 0.24.0)](bilder/optionen-system.png)

Die Seite hat acht große Kacheln in zwei Gruppen, je vier unter **Wartung**
und unter **Oberfläche**. Jede Kachel nennt in einer Zeile, was sie tut.

**Wartung**

- **Logansicht öffnen:** alle gepufferten Zeilen der Oberfläche (bis 200) in
  einem Dialog.
- **Nach Updates suchen:** zeigt nur „Noch nicht verfügbar“ (#20).
- **Passwort ändern:** ändert das Passwort für **Beenden**, siehe
  [Beenden-Passwort](#beenden-passwort).
- **Experten:** die Einbau-Werte des Autos, nur mit dem
  [Beenden-Passwort](#beenden-passwort), siehe [Experten](#experten).

**Oberfläche**

- **Neustart:** startet **nur die Oberfläche** neu. Vorher kommt die Frage
  „Oberfläche neu starten?“: **Neu starten** startet neu, **Abbrechen** oder
  Antippen außerhalb des Dialogs lässt alles, wie es ist. Ein Passwort braucht
  es nicht. Auf dem Pi übernimmt systemd den Neustart; Backend und Musik laufen
  weiter. Im Log steht davor „Restart requested by user“, so ist ein gewollter
  Neustart von einem Absturz zu unterscheiden (#173).
- **Beenden**: der **Wartungsmodus**. Die Kachel steht im selben Blau wie die
  anderen; vor einem versehentlichen Beenden schützt das Passwort (#310). Fragt nach dem
  [Beenden-Passwort](#beenden-passwort) und beendet dann die Oberfläche.
  Vorher schaltet sie das Netzteil in den Service-Modus, damit es den Pi
  nicht abschaltet, während man an der Konsole arbeitet (#233); siehe
  [Beenden](#beenden).
- **Lizenzen:** die Lizenztexte der Software, die CarNine mitbringt, siehe
  [Lizenzen](#lizenzen).
- **Version:** zeigt die Versionsnummer der Oberfläche und darunter das Datum
  des Builds (z. B. `0.18.0` und `2026-10-14`). Auf einem Gerät mit
  Netzteil-Modul stehen Version und Datum in einer Zeile, darunter die
  Firmware des Netzteils, z. B. „Netzteil: V2.4.1“. Solange das Netzteil noch
  nicht geantwortet hat oder stumm ist, steht dort „Netzteil: –“ (#154). Die
  Kachel ist nur eine Anzeige.

### Experten

Die Werte, die man einmal je Auto beim Einbau einstellt (#207): Rückwärtsgang,
Tonausgabe, Netzteil. Fahrer- und Messe-Einstellungen gehören nicht dazu.

**Öffnen:** **Optionen → System → Experten**, dann das
[Beenden-Passwort](#beenden-passwort) eingeben. Ohne richtiges Passwort bleibt
die Seite zu. Das Passwort wird bei jedem Öffnen gefragt.

**Aufbau:** Die Werte stehen unter Überschriften (z. B. **Rückwärtsgang**,
**Tonausgabe**, **Netzteil**), jeder mit einer Zeile Hilfe. Darunter steht
klein, woher der Wert kommt: **Vorgabe** oder der Name der Datei, die ihn setzt
(z. B. `99-ui.toml`), und **gilt nach Neustart**, solange der Wert erst nach
einem Neustart wirkt. Die Seite kennt selbst keinen Wert: Sie zeigt, was das
Backend nennt, in der Sprache der Oberfläche (#217): Überschriften,
Bezeichnungen, Hilfe und die Namen der Auswahl. Die Meldungen der Prüfung
beim Speichern bleiben, wie das Backend sie schreibt (meist englisch). Wird
die Sprache umgestellt, während die Seite offen ist, lädt sie die Texte neu;
ungespeicherte Änderungen bleiben dabei erhalten.

![Experten, oben Rückwärtsgang: Quelle mit den Knöpfen keine, GPIO-Eingang (gewählt) und Vorführung (über gRPC), die Zeile links markiert und mit „geändert“; darunter GPIO-Chip /dev/gpiochip0 mit „Vorgabe“; unten die Leiste „Geänderte Werte: 1“ mit Verwerfen und Speichern](bilder/optionen-experten.png)

![Experten weiter unten: Pegel hinten 30 % aus config.toml mit Zurücksetzen, dann Netzteil mit den Schaltern Netzteil angeschlossen (aus), Endstufe über Relais 3 und Mit der Zündung herunterfahren (beide an)](bilder/optionen-experten-netzteil.png)

| Art des Werts | Ändern |
|---|---|
| Schalter (an/aus) | die Zeile antippen |
| Zahl | die Zeile antippen; ein Dialog mit der Zifferntastatur zeigt den erlaubten Bereich (z. B. „Erlaubt: 0 bis 511“) und nimmt nichts außerhalb an |
| Text | die Zeile antippen; Dialog mit der Tastatur, höchstens so viele Zeichen wie angegeben |
| Auswahl bis 4 Möglichkeiten | Knöpfe direkt in der Zeile |
| Auswahl ab 5 Möglichkeiten | die Zeile antippen; eine Liste zum Auswählen |
| Soundkarte | wie eine Auswahl, zuerst **Vorgabe des Systems**; eine gespeicherte Karte, die gerade fehlt, steht als „… (nicht gefunden)“ dabei |

- Optionale Werte, die gesetzt sind, haben **Zurücksetzen**: Dann gilt wieder
  die Vorgabe (oder eine andere Konfigurationsdatei).
- Geänderte Zeilen haben links einen Strich in der Primärfarbe und unten
  „geändert“ bzw. „wird zurückgesetzt“.

**Speichern:** Sobald etwas geändert ist, erscheint unten eine Leiste
„Geänderte Werte: 2“ mit **Verwerfen** und **Speichern**. Gespeichert werden
nur die geänderten Werte, alle in einem Schritt. Das Backend prüft dabei die
ganze Konfiguration:

| Antwort | Was die Seite zeigt |
|---|---|
| gespeichert | kurz „Gespeichert“; die Werte stehen in `/etc/carnine/config.d/99-ui.toml` und gelten nach einem Neustart des Geräts |
| Wert falsch oder Konfiguration ungültig | „Nicht gespeichert:“ mit dem Grund des Backends (meist englisch); die Änderungen bleiben auf der Seite, nichts ist gespeichert |
| Passwort inzwischen geändert | der Passwort-Dialog kommt noch einmal, danach wird gespeichert |
| Backend antwortet nicht | „Das Backend antwortet nicht. Es wurde nichts gespeichert.“ |

Oben auf der Seite steht „Markierte Werte gelten erst nach einem Neustart des
Geräts.“, solange ein Wert auf einen Neustart wartet. Einen Neustart-Knopf hat
die Seite nicht. Hat das Backend `99-ui.toml` beim Start weggelassen, weil die
Konfiguration damit ungültig gewesen wäre, steht oben rot „Einbau-Einstellungen
ungültig, vorige Fassung aktiv“ mit dem Grund. Andere Dateien in
`/etc/carnine/config.d/` lässt das Backend genauso weg, wenn sie fehlerhaft
sind, und startet ohne sie; ist `/etc/carnine/config.toml` selbst unbrauchbar,
läuft es mit den eingebauten Grundwerten. Das steht im Log des Backends, die
Oberfläche zeigt es noch nicht (#411).

**Verlassen mit ungespeicherten Änderungen:** Der Zurück-Pfeil und ein Tipp im
Seitenmenü fragen „Änderungen verwerfen?“. **Abbrechen** bleibt auf der Seite,
**Verwerfen** gibt die Änderungen auf. Legt man den Rückwärtsgang ein, kommt die
Kamera ohne Frage, die Änderungen sind dann weg. Im Messe-Modus springt die
Oberfläche nicht zur Karte, solange Änderungen offen sind.

**Welche Werte das Backend nennt** (Stand 0.22.0, CAN-Werte seit #137; kommt im Backend einer dazu,
erscheint er ohne Änderung der Oberfläche):

| Überschrift | Schlüssel | Bezeichnung |
|---|---|---|
| Rückwärtsgang | `reverse_gear.source` | Quelle (keine, GPIO-Eingang, CAN-Nachricht, Vorführung über gRPC) |
| | `reverse_gear.gpio_chip` | GPIO-Chip |
| | `reverse_gear.gpio_line` | GPIO-Leitung (0 bis 511) |
| | `reverse_gear.active_low` | Aktiv bei Masse |
| | `reverse_gear.bias` | Widerstand |
| | `reverse_gear.debounce_ms` | Entprellen (ms) |
| | `reverse_gear.can_interface` | CAN-Schnittstelle |
| | `reverse_gear.can_id` | CAN-ID (dezimal, z. B. 291 für 0x123) |
| | `reverse_gear.can_extended` | Erweiterte ID |
| | `reverse_gear.can_byte` | Datenbyte (0 bis 7) |
| | `reverse_gear.can_mask` | Bitmaske (dezimal) |
| | `reverse_gear.can_value` | Wert für eingelegt (dezimal) |
| | `reverse_gear.timeout_ms` | Zeitlimit (ms) |
| Tonausgabe | `audio.output_card` | Ausgang (Soundkarte) |
| | `audio.mixer_control` | Lautstärkeregler |
| | `audio.channels` | Kanäle (2, 4, 6) |
| | `audio.rear_percent` | Pegel hinten (%) |
| Netzteil | `power_supply.enabled` | Netzteil angeschlossen |
| | `power_supply.amplifier_relay` | Endstufe über Relais 3 |
| | `power_supply.shutdown_on_poweroff` | Mit der Zündung herunterfahren |

**Ton über vier Boxen (AC-3):** Dort bei **Ausgang** **Vorgabe des
Systems** lassen. Wählt man eine andere Karte, kommt der Ton dort heraus
statt über die vier Boxen (siehe
[Ton über vier Boxen](ton-vier-boxen.md)). Für die Klinke siehe
[Ton über die Klinke](ton-klinke.md).

Mehr zur Datei `99-ui.toml` und zum Prüfen über die Kommandozeile in
[docs/07](../07-deployment.md) („`99-ui.toml`: the values of the expert page“).

### Beenden

**Beenden** fragt nach dem Passwort. **Bestätigen** oder **Fertig** auf der
Tastatur schickt es zur Prüfung an das Backend; solange es prüft (etwa eine
Sekunde), steht unter dem Feld „Wird geprüft …“. Bei falscher Eingabe erscheint
„Falsches Passwort“ und das Feld ist wieder leer. **Abbrechen** oder Antippen
außerhalb des Dialogs bricht ab.

Das **Auge** im Feld zeigt die Eingabe, ein zweiter Tipp blendet sie wieder
aus. Das Passwort steht sonst nur als Punkte da.

Nach dem richtigen Passwort bittet die Oberfläche das Backend, das Netzteil im
**Service-Modus** zu halten (Watchdog aus), und wartet darauf höchstens 2
Sekunden; dann beendet sie sich, auch wenn keine Antwort kam (#233). Ohne
Netzteil-Modul ändert das nichts. Beim nächsten Start der Oberfläche endet der
Service-Modus wieder, das Netzteil wacht dann wieder über den Pi. Ein Neustart
des Backends oder des Pi beendet ihn ebenfalls. **Neustart** (statt Beenden)
schaltet nichts am Netzteil um.

Ist das Backend nicht erreichbar, beendet sich die Oberfläche **nicht**. Unter
dem Feld steht „Das Passwort kann gerade nicht geprüft werden. Bitte versuchen
Sie es gleich noch einmal.“, der Dialog bleibt offen, und ein erneutes
**Bestätigen** versucht es noch einmal.

Die Oberfläche startet danach **absichtlich nicht** von selbst neu: Wer das
Passwort kennt, soll am Gerät eine Konsole bekommen und dort arbeiten können.
Im Log steht davor „Exit requested by user“.
Etwa 5 Sekunden nach dem Beenden erscheint die Text-Anmeldung. Das Backend
läuft weiter. Zurück zur Oberfläche mit `sudo systemctl start carnine-frontend`
oder einem Neustart des Geräts. Stürzt die Oberfläche dagegen ab, startet
systemd sie nach 3 Sekunden neu, ohne dass die Konsole dazwischen erscheint.

![Dialog „Passwort erforderlich“ mit leerem Feld und dem Auge, Abbrechen und Bestätigen, darunter die Tastatur](bilder/optionen-beenden.png)

### Beenden-Passwort

Das Passwort steht **nicht in dieser Anleitung**. Wer das Gerät eingerichtet
hat, kennt es. Das Backend hält es nur als Hash (Argon2id); die Oberfläche
speichert es nirgends. Ändern: **System → Passwort ändern**. Der
Dialog fragt Schritt für Schritt, mit je einem Feld:

1. **Das aktuelle Passwort.** Ist es falsch, steht „Falsches Passwort“ und es
   geht nicht weiter.
2. **Das neue Passwort**, 4 bis 64 Zeichen. Ist es kürzer oder länger, steht
   „Das neue Passwort muss 4 bis 64 Zeichen lang sein.“
3. **Das neue Passwort noch einmal.** Stimmen die beiden nicht überein, geht es
   zurück zu Schritt 2.

Danach steht „Das Passwort wurde erfolgreich geändert.“, **Fertig** schließt den
Dialog. Das neue Passwort gilt sofort, übersteht einen Neustart und eine
Neuinstallation der Pakete (`deploy_pi.sh`). Ist das Backend zwischendurch
nicht erreichbar, bleibt der Dialog auf dem Schritt und meldet es; dann noch
einmal **Weiter** bzw. **Bestätigen**.

Zurück auf das Passwort aus der Konfiguration (`config.toml`) geht es mit
`sudo rm /etc/carnine/config.d/30-exit-password.toml` und einem Neustart des
Backends (`sudo systemctl restart carnine-backend`).

### Lizenzen

**System → Lizenzen** listet die Lizenztexte der Software, die im Gerät steckt
(#123). Ein Tipp auf eine Zeile öffnet den Text; der Pfeil oben links führt
zurück zur Liste („Zurück zu Lizenzen“), von dort zurück zu **System**.

- **Oben** die Texte des Systems, so wie das Backend sie in `/usr/share/doc`
  findet: Quellcode-Angebot (GPL/LGPL), CarNine Backend, Rust-Bibliotheken im
  Backend, CarNine Oberfläche, ivi-homescreen, MapLibre (Karte), Valhalla und
  Stimme. Was auf einem Gerät nicht installiert ist, fehlt in der Liste.
- **Zuletzt** „Flutter und Dart-Pakete“: die Lizenzen der Oberfläche selbst,
  nach Paket sortiert. Die gibt es immer.
- Die Überschriften stehen in der Sprache der Oberfläche, die Lizenztexte
  selbst im Original (meist Englisch). Eine Überschrift, die das Backend neu
  dazubringt, steht so da, wie es sie schickt (deutsch).
- **Lange Texte** (die Rust-Bibliotheken haben fast 7000 Zeilen): Die Leiste
  am rechten Rand lässt sich ziehen, damit ist man sofort an jeder Stelle.
  Zeilen werden an die Breite angepasst umbrochen.
- **Backend nicht erreichbar:** Über der Liste steht „Die Lizenzen des Systems
  sind gerade nicht verfügbar.“ mit **Erneut versuchen**; die Flutter- und
  Dart-Lizenzen stehen trotzdem darunter.
