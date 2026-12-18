# Nach der Installation: Passwort, Gerätename, WLAN, Kartendaten

[← Übersicht](README.md)

Ein frisch geschriebenes Image hat ein **bekanntes Standardpasswort**, einen
Namen, den das Gerät sich beim ersten Start selbst gibt, und **keine
Kartendaten**. Passwort und Namen sollte man gleich nach dem ersten Start
anpassen, spätestens bevor das Gerät in ein fremdes Netz oder ins Auto kommt.
WLAN ist ab Werk aus und lässt sich mit einem Befehl einrichten. Die
Kartendaten holt sich das Gerät mit einem Befehl selbst.

Wie das Image auf die Karte kommt, steht unter
[Image auf die SD-Karte schreiben](image-schreiben.md).

## Was das Image mitbringt

| | Wert nach dem ersten Start |
|---|---|
| Benutzer | `pi` (darf `sudo`, fragt dabei nach dem Passwort) |
| Passwort | `raspberry`, außer das Image wurde mit `-t rootpassword:<passwort>` gebaut |
| SSH | an, mit Passwort; Images für das Waveshare-Panel zusätzlich mit dem Schlüssel aus dem Bau |
| Gerätename | `carnine-pc-` und die letzten vier Stellen der Seriennummer, z. B. `carnine-pc-a869` (#62) |
| Im Netz | über DHCP, per mDNS als `<name>.local` erreichbar |

`root` hat kein Passwort und kann sich nicht anmelden.

**Es gibt zwei Passwörter**, beide sind ab Werk bekannt oder lassen sich
erfragen:

| Passwort | Ab Werk | Ändern |
|---|---|---|
| Benutzer `pi` (Anmeldung, SSH, `sudo`) | `raspberry` | gleich nach dem ersten Start, siehe [Passwort ändern](#passwort-ändern) |
| **Optionen → System → Beenden** in der Oberfläche | steht nicht in dieser Anleitung | in der Oberfläche unter **System → Passwort ändern**, siehe [Optionen](optionen.md#beenden-passwort) |

Beide gehören nach der Inbetriebnahme geändert.

Solange `pi` noch das Standardpasswort hat, erscheint bei **jeder
Anmeldung**, an der Konsole wie per SSH, diese Warnung:

```text
WARNUNG: Der Benutzer 'pi' hat noch das Standardpasswort.
Jeder im selben Netz kann sich damit per SSH anmelden.
Bitte jetzt mit 'passwd' ein eigenes Passwort setzen.
```

Darunter steht derselbe Text auf Englisch. Befehle per SSH ohne Terminal
(z. B. `deploy_pi.sh`) bleiben still.

## Anmelden

- **Über das Netz:** `ssh pi@carnine-pc-a869.local` (den eigenen Namen
  einsetzen). Wer den Namen nicht kennt, findet ihn im Router unter den
  DHCP-Geräten oder mit `avahi-browse -at` auf einem Linux-Rechner.
- **Am Gerät** mit einer USB-Tastatur: **Strg + Alt + F2** wechselt zur
  zweiten Konsole (`tty2`), dort wartet immer eine Text-Anmeldung. Die
  Oberfläche läuft weiter, **Strg + Alt + F1** führt zu ihr zurück. Oder
  **Optionen → Beenden** in der Oberfläche, danach erscheint die
  Text-Anmeldung auf dem ersten Bildschirm ([Optionen](optionen.md#system)).

## Passwort ändern

Angemeldet als `pi`:

```sh
passwd
```

Erst das alte Passwort, dann zweimal das neue. Es gilt sofort für SSH, die
Konsole und `sudo`. Die Warnung ist danach ohne Neustart weg, bei der
nächsten Anmeldung erscheint sie nicht mehr. Dafür prüft
`carnine-password-check` beim Start und bei jeder Änderung von `/etc/shadow`,
ob noch das Standardpasswort gilt.

Wurde das Image mit einem eigenen `-t rootpassword:…` gebaut, ist das alte
Passwort dieses und nicht `raspberry`.

### Anmelden mit Passwort über SSH abschalten (wahlweise)

Nur, wenn die Anmeldung mit dem **eigenen SSH-Schlüssel** schon klappt, sonst
sperrt man sich aus. Am Gerät bleibt die Anmeldung mit Passwort möglich.

```sh
echo 'PasswordAuthentication no' | sudo tee /etc/ssh/sshd_config.d/10-nur-schluessel.conf
sudo systemctl reload ssh
```

In einem **zweiten** Fenster prüfen, dass `ssh pi@<name>.local` noch geht,
bevor man das erste schließt. Rückgängig: die Datei löschen und `ssh` neu
laden.

## Gerätenamen ändern

Den aktuellen Namen zeigt `hostname`. Ein neuer Name besteht aus
Kleinbuchstaben, Ziffern und Bindestrichen, ohne Bindestrich am Anfang oder
Ende, höchstens 63 Zeichen. Beispiel `jeep-carpc`:

```sh
sudo carnine-rename jeep-carpc
sudo reboot
```

`carnine-rename` meldet „Name geändert: carnine-pc-a869 → jeep-carpc“. Einen
Namen, der nicht geht (Großbuchstaben, Leerzeichen, Umlaute), lehnt es mit
einer Fehlermeldung ab und ändert nichts.

- Es schreibt `/etc/hostname`, die Zeile `127.0.1.1` in `/etc/hosts` und den
  laufenden Namen in einem Schritt.
- Nach dem Neustart meldet sich das Gerät mit dem neuen Namen beim DHCP-Server
  und per mDNS: `ssh pi@jeep-carpc.local`. Ein bekannter Host-Schlüssel unter
  dem alten Namen stört nicht, er gehört nur zum alten Namen.
- Der Name bleibt. Den Namen mit der Seriennummer vergibt das Image nur
  **einmal**, beim allerersten Start (`carnine-hostname.service`, gemerkt in
  `/var/lib/carnine/hostname-set`). Danach fasst es ihn nicht mehr an.

### Bluetooth-Name

Am Handy heißt CarNine ab Werk **carnine**, auch nach `carnine-rename`: Den
Bluetooth-Namen setzt das Backend aus seiner Konfiguration. Stehen zwei
CarNine in Reichweite, zeigt das Handy zweimal denselben Namen und erwischt
leicht das falsche. Dann einem davon einen eigenen Namen geben, z. B.
`carnine-jeep`:

```sh
printf '[bluetooth]\nname = "carnine-jeep"\n' | sudo tee /etc/carnine/config.d/50-bluetooth-name.toml
sudo systemctl restart carnine-backend
```

Der Name darf nicht leer sein, höchstens 248 Bytes. Ist er es doch, lässt das
Backend die ganze Datei beim Start weg und behält den Namen aus den übrigen
Dateien, sonst **carnine**; im Log steht `configuration drop-in left out` mit
dem Grund. Das gilt für jede Datei in `/etc/carnine/config.d/`: Eine
fehlerhafte Datei hält den Start nicht auf. Gekoppelte Handys bleiben
gekoppelt; am Handy steht der alte Name, bis es neu verbindet oder neu sucht.

### Fester Name im Router

Hängt im Router eine feste Adresse am **Namen** (z. B. `carnine-pc`), passt
ein neues Image mit `carnine-pc-xxxx` nicht mehr dazu und bekommt eine andere
Adresse. Dann entweder den Eintrag im Router auf den neuen Namen ändern oder
dem Gerät wie oben wieder den alten Namen geben. Ein Eintrag über die
**MAC-Adresse** ist davon nicht betroffen.

Steckt man die SD-Karte in einen anderen Pi um, wandert der Name mit, auch der
mit der alten Seriennummer. Er wird nicht neu vergeben.

## WLAN einrichten

Ab Werk ist WLAN aus, das Gerät hängt nur am Kabel. Ein Befehl richtet das
WLAN ein:

```sh
sudo carnine-wlan
```

1. Er schaltet WLAN ein und zeigt die Netze in Reichweite als nummerierte
   Liste, das stärkste zuerst.
2. Er fragt „Nummer oder Name des Netzes:“, dann nach dem **Passwort**. Es
   erscheint beim Tippen nicht. Leer lassen heißt offenes Netz, sonst sind
   es 8 bis 63 Zeichen.
3. Er wartet bis zu 30 Sekunden auf eine Adresse und meldet „Verbunden,
   Adresse …“. Kommt keine, steht dort „nach 30 s keine Adresse. Passwort
   falsch oder Netz zu weit weg?“. Dann einfach noch einmal aufrufen.

Das Netz bleibt gespeichert, und WLAN bleibt auch über einen Neustart an. Gespeichert wird nur
ein daraus berechneter Schlüssel, nicht das Passwort selbst, in einer Datei,
die nur root lesen kann. Ein weiterer Aufruf fügt ein **zweites Netz** hinzu,
z. B. Zuhause und den Hotspot vom Handy. Richtet man dasselbe Netz noch einmal
ein, ersetzt das den alten Eintrag, etwa nach einem neuen Passwort.

| Aufruf | Wirkung |
|---|---|
| `sudo carnine-wlan --ssid <name>` | dasselbe ohne Suche, auch für ein verstecktes Netz, das in der Liste fehlt |
| `sudo carnine-wlan --country AT` | anderes Land für die Funkkanäle, zwei Großbuchstaben (Vorgabe `DE`) |
| `sudo carnine-wlan --band 5` | speichert das Netz nur für **5 GHz**, siehe unten |
| `sudo carnine-wlan --interface <name>` | nimmt dieses WLAN-Gerät, z. B. `wlan1` für einen USB-Stick neben dem eingebauten WLAN |
| `sudo carnine-wlan --status` | zeigt Netz, Zustand und Adresse |
| `sudo carnine-wlan --off` | schaltet WLAN aus, auch über Neustarts. Die Netze bleiben gespeichert |
| `sudo carnine-wlan --on` | schaltet es mit den gespeicherten Netzen wieder ein, ohne Abfrage |

Findet die Suche nichts, meldet er „kein Netz gefunden“ und nennt `--ssid`.
Hat das Gerät gar kein WLAN, steht dort „kein WLAN-Gerät gefunden“.

**Band und WLAN-Gerät:**

- **Band in der Liste:** Hinter jedem Netz steht, wo es zu sehen ist, z. B.
  „Garage (2,4 GHz)“, „Handy (5 GHz)“ oder „(2,4+5 GHz)“. `--status` zeigt
  auch die Frequenz.
- **`--band 5`:** Das Netz wird nur für 5 GHz gespeichert. So kommt sich das
  WLAN nicht mit Bluetooth in die Quere, das ebenfalls auf 2,4 GHz funkt.
  Dann muss auch der Hotspot am Handy auf 5 GHz laufen.
- **Netz nur auf 2,4 GHz:** Ist es mit `--band 5` nur auf 2,4 GHz zu sehen,
  bricht der Befehl vor der Passwortfrage ab und speichert nichts. Das gilt
  auch für einen eingetippten Namen und für `--ssid`. Er meldet:
  „… ist nur auf 2,4 GHz zu sehen, dieses Gerät nimmt nur 5 GHz (BAND=5).
  Hotspot am Handy auf 5 GHz stellen und noch einmal aufrufen, oder einmalig
  mit --band any.“ Ist das Netz gar nicht zu sehen, wird es als verstecktes
  Netz für 5 GHz gespeichert, und der Befehl sagt das dazu.
- **Vorgabe:** Ohne `--band` gilt `BAND=` aus `/etc/carnine/wlan.conf`.
  Fehlt sie, gilt `any`, alle Bänder wie bisher. Das Image setzt
  `BAND=` nicht, siehe [WLAN-Stick statt eingebautem WLAN](#wlan-stick-statt-eingebautem-wlan-nicht-empfohlen).
- **Band wechseln:** Das Band gilt ab dem Einrichten des Netzes. Wer es
  wechseln will, richtet das Netz noch einmal ein.

### WLAN-Stick statt eingebautem WLAN (nicht empfohlen)

**Wir empfehlen diesen Umbau nicht.** Er steht hier für alle, die Musik vom
Handy (Bluetooth) und gleichzeitig WLAN brauchen, z. B. den Hotspot vom Handy
für Karten oder Updates. Ab Werk nimmt `carnine-wlan` das eingebaute WLAN;
den Treiber für den Stick bringt das Image nur mit (ab Image 0.24.0).

**Warum überhaupt:** WLAN und Bluetooth teilen sich im Pi 4 einen Chip und
eine Antenne. Musik vom Handy funkt dauernd auf 2,4 GHz, eingebautes WLAN
daneben kann sich damit stören. Wer nur Bluetooth **oder** nur WLAN nutzt,
braucht den Stick nicht.

**Was dabei schiefgehen kann:**

- **Lücken im Ton**, wenn Hotspot und Musik vom selben Handy kommen. Im Test
  fehlten in 5 Minuten 1,6 Sekunden Ton, die längste Lücke war gut eine halbe
  Sekunde. Ohne Hotspot gab es keine Lücken. Das Handy schafft beides
  gleichzeitig offenbar nicht ganz. Abhilfe: einen größeren Puffer einstellen
  (siehe unten) oder Hotspot und Musik von zwei verschiedenen Geräten.
- **Der Stick taugt nur für 5 GHz.** Auf 2,4 GHz meldet er sich zwar an,
  sendet danach aber nichts mehr. Deshalb gehört `BAND=5` dazu, und der
  Hotspot am Handy muss 5 GHz können.
- **Gespeicherte Netze müssen neu eingerichtet werden**, auch das Heimnetz.

**Was man braucht:**

- einen USB-WLAN-Stick mit dem Chip **Realtek RTL8822BU** (USB-Kennung
  `0bda:b812`). Nur dieser Chip ist getestet.
- einen **USB-Hub mit eigenem Netzteil**. Der Stick zieht bis zu 0,5 A.
  Direkt am Pi ist er im Test einmal abgefallen, am Hub nie.
- ein Handy, dessen Hotspot **5 GHz** kann.

**Umstellen** (am Gerät, per SSH oder an der Konsole):

1. Den Stick in den Hub stecken, nicht direkt in den Pi.
2. Das eingebaute WLAN abschalten. Bluetooth bleibt dabei an:

   ```sh
   printf '\n[all]\ndtoverlay=disable-wifi\n' | sudo tee -a /boot/firmware/config.txt
   ```

3. Neue Netze nur noch für 5 GHz speichern:

   ```sh
   echo 'BAND=5' | sudo tee -a /etc/carnine/wlan.conf
   ```

4. Neu starten: `sudo reboot`.
5. Am Handy den Hotspot auf **5 GHz** stellen (bei Samsung: *Mobiler Hotspot
   → Band → 5 GHz*). Dort auch das automatische Ausschalten auf **Nie**
   stellen, sonst schaltet das Handy den Hotspot nach einigen Minuten ohne
   Gerät ab.
6. Die Netze neu einrichten mit `sudo carnine-wlan`, wie oben beschrieben.
   Der Stick ist jetzt das einzige WLAN-Gerät und wird von selbst genommen.
   Netze, die vorher gespeichert waren, gelten sonst weiter für alle Bänder.
7. Prüfen mit `sudo carnine-wlan --status`: Die Frequenz muss mit 5 beginnen,
   z. B. `freq=5180`.

**Größerer Puffer bei Lücken im Ton:** Der Puffer für Musik vom Handy ist
ab Werk 500 ms und lässt sich auf 100 bis 1500 ms stellen, z. B. auf 1000:

```sh
printf '[bluetooth]\nbuffer_ms = 1000\n' | sudo tee /etc/carnine/config.d/50-bluetooth-puffer.toml
sudo systemctl restart carnine-backend
```

Der Ton fängt dann beim Start etwas später an.

**Zurück zum eingebauten WLAN:**

1. In `/boot/firmware/config.txt` die Zeile `dtoverlay=disable-wifi`
   löschen (`sudo nano /boot/firmware/config.txt`).
2. In `/etc/carnine/wlan.conf` die Zeile `BAND=5` löschen.
3. `sudo reboot`, danach die Netze mit `sudo carnine-wlan` neu einrichten.

## Kartendaten installieren

Kacheln, Namensdatenbank, Routing-Kacheln und Demo-Tour sind **nicht im
Image**, dafür sind sie zu groß. Bis sie da sind, zeigt die Kartenseite
„Keine Kartendaten installiert“ ([Karten](karte.md)). Wer ein Kartenpaket
weitergibt, gibt auch einen **Freigabe-Link** dazu heraus (MagentaCloud oder
eine andere Nextcloud). Der Link steht nicht im Image.

Das Gerät braucht dafür Netz, ein **Netzwerkkabel** oder [WLAN](#wlan-einrichten),
und eine Karte mit mindestens 16 GB, besser 32 GB. Das Paket
für Hessen lädt etwa 3,8 GB und belegt entpackt etwa 7,6 GB.

```sh
sudo carnine-install-maps
```

Der Befehl fragt nach dem Link, z. B. `https://magentacloud.de/s/…`. Den
Link dort einfügen. Man kann ihn auch mit `--link <link>` gleich mitgeben,
aber dann schreibt `sudo` ihn mit der ganzen Befehlszeile ins Systemprotokoll
des Geräts. Wer den Link nicht weitergeben darf, nimmt deshalb die Abfrage.
Danach:

1. Er prüft, ob genug Platz frei ist, und bricht sonst vorher ab.
2. Er lädt das Paket. **Bricht das ab** (Netz weg, Strom weg), einfach
   denselben Befehl noch einmal aufrufen. Er macht dort weiter.
3. Er prüft die Prüfsummen. Bei einem Fehler löscht er die Datei und bittet
   um einen neuen Aufruf.
4. Erst dann stoppt er Oberfläche, Backend und Valhalla. Der Bildschirm ist
   dabei kurz ohne Oberfläche. Er entpackt die Dateien, prüft sie noch einmal
   und startet die Dienste wieder, auch wenn etwas schiefgeht.
5. Am Ende steht „Fertig. Die Karte ist nach dem Neustart der Dienste in etwa
   einer Minute da.“

Dateien, die schon installiert sind, überspringt er. Ein zweiter Aufruf mit
demselben Paket meldet „Die Kartendaten sind schon installiert, nichts zu
tun.“

### Vom USB-Stick

Ohne Netz geht es mit dem Paketordner auf einem USB-Stick, z. B. so (das
Gerät des Sticks zeigt `lsblk`):

```sh
sudo mount /dev/sda1 /mnt
sudo carnine-install-maps --dir /mnt/karten-hessen
sudo umount /mnt
```

`--dir` nennt den Paketordner selbst, also den Ordner mit `INHALT`,
`SHA256SUMS` und den `.zst`-Dateien. Wie man so ein Paket baut, steht in
`resources/debos/README.md` (`pack_maps.sh`).

Wie lange das dauert, hängt vor allem von der Leitung ab. Auf dem Test-Pi
(Pi 4, Kabel, Anschluss mit etwa 300 Mbit/s) hat das Paket für Hessen mit
Laden und Entpacken knapp 6 Minuten gebraucht. Mit 50 Mbit/s dauert allein
das Laden der 3,8 GB gut 10 Minuten (gerechnet, nicht gemessen).

Auch die **SD-Karte** zählt: Auf einer langsamen 32-GB-Karte dauerte
`--dir` mit dem Paket für Hessen 58 Minuten (14.10.2026), davon gut 50 für
das Entpacken. Während das Programm Backend und Oberfläche anhält, kann
auf dem Bildschirm eine Kernel-Meldung wie `INFO: task kworker … blocked
for more than 120 seconds` erscheinen. Das ist nur eine Warnung, weil die
Karte so lange beschäftigt ist; die Installation läuft weiter. Mit einer
schnellen Karte (A1/A2, U3/V30) sollte beides nicht vorkommen (noch nicht
gemessen).
