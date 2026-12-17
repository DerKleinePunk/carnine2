# Karten

[← Inhalt](README.md)

Offline-Karte aus den lokal installierten Kacheln (`/var/lib/carnine/maps/`);
Suche, Standortname und Routen kommen vom Backend (Valhalla und
Namensdatenbank). Die Karte selbst funktioniert auch ohne Backend. Das Image
bringt keine Kartendaten mit. Die Karte von Hessen installiert man nach dem
ersten Start ([Kartendaten installieren](nach-der-installation.md#kartendaten-installieren)).

![Karte ohne Route bei Radmühl: Suchfeld oben, Knöpfe rechts, Höhenlinien mit der Höhe 400, unten rechts „© OpenMapTiles © OpenStreetMap-Mitwirkende“ und „Höhen: EU-DEM (Copernicus), DGM Österreich, USGS“, unten links der Standort](bilder/start.png)

Ganz unten rechts auf der Karte stehen in sechs kurzen Zeilen untereinander
„© OpenMapTiles © OpenStreetMap-Mitwirkende“ und „Höhen: EU-DEM (Copernicus),
DGM Österreich, USGS“. Die Kartendaten kommen von [OpenStreetMap](https://www.openstreetmap.org/copyright),
die Kacheln sind nach dem Schema von [OpenMapTiles](https://openmaptiles.org/)
gebaut. Die Höhenangaben sind die Quellen der Höhenlinien. Die Lizenzen
verlangen diese Hinweise ([Lizenzen](lizenzen.md#kartendaten-und-sprachausgabe)).
Während einer Route stehen sie neben der Leiste mit Ankunft und Distanz, die
dafür rechts etwas schmaler ist.

**Höhenlinien.** Sind sie auf dem Gerät installiert, zeigt die Karte beim
Hineinzoomen Linien gleicher Höhe: erst alle 50 m, näher alle 10 m, ganz nah
mit der Höhe in Metern. Sie liegen unter Straßen und Gebäuden; Straßen- und
Ortsnamen gehen vor. Ohne Höhenlinien sieht die Karte aus wie bisher.
Höhenlinien kommen mit dem Kartenpaket: Ein Paket mit Höhenlinien installiert
man wie jedes andere mit `sudo carnine-install-maps`
([Kartendaten installieren](nach-der-installation.md#kartendaten-installieren)).
Ob ein Paket sie enthält, steht in seiner `LIESMICH.txt`.

## Karte bewegen

- **Ein Finger:** verschieben. Das beendet den Folgemodus (siehe unten).
- **Zwei Finger** oder **Doppeltipp:** zoomen. Hinein geht es bis Stufe 17, hinaus bis Stufe 8 (etwa ein Bundesland).
- Drehen per Geste ist ausgeschaltet.
- Tipp auf die Karte entfernt eine Ortsmarkierung.

Fehlen die Kartendaten, steht dort „Keine Kartendaten installiert“. Wie man sie
installiert: [Nach der Installation](nach-der-installation.md#kartendaten-installieren).

## Knöpfe am rechten Rand

| Knopf | Wirkung |
|---|---|
| ![Symbol Plus](bilder/symbole/add.svg) / ![Symbol Minus](bilder/symbole/remove.svg) | eine Zoomstufe hinein bzw. heraus |
| ![Symbol Kompass](bilder/symbole/explore.svg) **Kompass** (aus) | Navigationsmodus an: Karte folgt der eigenen Position, **Fahrtrichtung oben** – zentriert also auch wieder auf die Position. Die Beschriftung dreht mit, siehe [Während der Fahrt](#während-der-fahrt) |
| ![Symbol Navigation](bilder/symbole/navigation.svg) **Navigation** (an) | zurück auf **Norden oben**; die Karte folgt weiter |

Einen eigenen „Zentrieren“-Knopf gibt es nicht; nach dem Verschieben holt der
Kompass-Knopf die Position zurück.

**Zoom beim Folgen:** Jedes Mal, wenn die Karte anfängt, der eigenen Position
zu folgen – nach dem Start, nach dem Laden einer Route und mit dem
Kompass-Knopf –, geht sie auf die eingestellte Zoomstufe, ab Werk 16. Die Stufe
stellt man unter [Optionen → Karteneinstellungen → Karte](optionen.md#karteneinstellungen)
ein (14 bis 17). Mit zwei Fingern oder Plus/Minus
lässt sich weiter zoomen, die Karte folgt dabei weiter; dieser Zoom bleibt,
bis das Folgen das nächste Mal angeht.

## Ziel suchen und Route starten

1. Oben in **Ziel eingeben** tippen – die [Bildschirmtastatur](tastatur.md)
   öffnet sich.
2. Schon während des Tippens erscheinen bis zu 15 Treffer (vier Zeilen
   sichtbar, der Rest scrollt). Unter dem Namen steht **Art · Ort ·
   Entfernung**, z. B. „Straße · Alsfeld · 3,2 km“; das Symbol links zeigt die
   Art ebenfalls. Arten: Ort, Gebiet (Bundesland, Kreis …), POI, Berg,
   Gewässer, Straße. Ohne GPS-Position fehlt die Entfernung.

   Reihenfolge: genau passende Namen vor denen, die nur so anfangen („Fulda“
   vor „Fulda-Galerie“). Eine Stadt, deren Name mit dem ganzen Suchwort
   beginnt, zählt dabei als genau passend: „Frankfurt“ findet zuerst
   Frankfurt am Main, nicht das Dorf Frankfurt bei Scheinfeld. Danach kommen
   Orte, POIs, Berge, Gewässer, Straßen. Mit GPS-Position stehen Orte vorn,
   dann alles im Umkreis von 50 km, dann der Rest des Landes; so steht die
   Straße in der Nähe vor einem gleichnamigen Bahnhof weit weg. Große Städte
   gehen anderen Orten vor, sonst gilt: die nächsten zuerst („Hausen“ bei
   Alsfeld ist das Dorf in der Nähe). Ab drei Zeichen wird zuerst im Umkreis von
   50 km gesucht. Name und Ort lassen sich kombinieren: „Obergasse Alsfeld“
   findet die Obergasse in Alsfeld. Eine Haltestelle, die wie eine Straße im
   selben Ort heißt, steht hinter der Straße.

   Tippfehler verzeiht die Suche: Findet sie nichts, sucht sie mit ähnlichen
   Wörtern aus der Karte weiter („Frankfrut“ findet Frankfurt am Main,
   „Lauterbch“ Lauterbach). Ab vier Buchstaben darf ein Buchstabe falsch
   sein, fehlen oder zu viel sein, ab acht Buchstaben zwei; zwei vertauschte
   Buchstaben zählen als zwei Fehler. Umlaute dürfen ausgeschrieben werden:
   „Muecke“ findet Mücke, „Giessen“ Gießen, „Strasse“ Straße. Nach dem
   Einspielen einer neuen Karte oder eines Updates findet CarNine Tippfehler
   erst etwa eine Minute nach dem Start, Umlaute gleich.

   ![Zielsuche „Alsfeld“ mit Treffern „Ort · 39 km“ und „Ort · Kirtorf · 40 km“, darunter die Bildschirmtastatur](bilder/karte-suche.png)
3. **Treffer antippen:** Die Route wird von der aktuellen Position aus
   berechnet („Route wird berechnet …“), danach zeigt die Karte die ganze
   Route im Überblick, immer mit Norden oben, auch wenn die Karte vorher in
   Fahrtrichtung gedreht war. Start und Ziel bleiben frei von Abbiegekarte und
   Leiste unten, die schon jetzt erscheinen.

   ![Route im Überblick, Norden oben: türkise Linie von Radmühl bis zum Ziel Alsfeld, Abbiegekarte oben links mit dem Start, unten Ankunft, Dauer, Distanz und ABBRECHEN](bilder/karte-route.png)
4. Für die Fahransicht den **Kompass-Knopf** antippen.

Mögliche Meldungen: „Keine Treffer“, „Keine Route gefunden“, „Keine
GPS-Position“, „Route konnte nicht berechnet werden“, „Navigation nicht
erreichbar“ (Backend weg, rot).

## Während der Fahrt

![Navigationsmodus: Abbiegekarte oben links, Höhenlinien mit 400 und 450, unten Ankunft, Dauer, Fortschritt, Distanz und ABBRECHEN](bilder/karte-navigation.png)

- **Abbiegekarte** oben links: Manöver-Symbol, Entfernung, „NÄCHSTE
  ABBIEGUNG“ und Straßenname.
  - **Spuren:** In den letzten 2 km vor einer Ausfahrt, Gabelung oder
    Kreuzung stehen unten in der Abbiegekarte die Fahrspuren als Pfeile, von links
    nach rechts wie auf dem Wegweiser. Hell ist die Spur, auf der man ohne
    weiteren Wechsel durchkommt; nur wenn es die nicht gibt, die Spuren, von
    denen es überhaupt geht. Trägt eine Spur mehrere Pfeile, ist nur der hell,
    dem die Route folgt.
  - Die Spuren kommen nur, wo die Karte sie kennt (auf Autobahnen fast
    überall, in der Stadt seltener) und wo eine davon zur Route passt. Sonst
    bleibt die Abbiegekarte wie sonst. Bei sehr vielen Spuren werden die Pfeile
    kleiner.
  - Unter **Optionen → Karteneinstellungen → Karte → Spuranzeige** lassen
    sich die Spuren stattdessen **groß über der Karte** zeigen, mittig unter
    dem Suchfeld, und der Abstand auf 500 m oder 1 km verkürzen (#305), siehe
    [Optionen](optionen.md#karteneinstellungen).

    ![Große Spuranzeige auf der A 5, 1,2 km vor „Auf A 661 Richtung Oberursel/Bad Homburg“: fünf Spuren mittig unter dem Suchfeld, die vierte von links hell mit Pfeil nach rechts, die Abbiegekarte oben links ohne Spuren](bilder/karte-spuren-gross.png)
- **Leiste unten:** ANKUNFT (Uhrzeit aus der GPS-Zeit; nach Mitternacht
  „ANKUNFT MORGEN“, ab zwei Tagen „+2“ hinter der Uhrzeit), DAUER („35 min“,
  „4 h 49 min“, „2 h“), Fortschritt, DISTANZ. Mit Verkehrsmeldungen enthalten
  Ankunft und Dauer die Verzögerung durch Staus, siehe
  [Verkehr auf der Route](#verkehr-auf-der-route).
- **REC** oben rechts (klein, rot): Die Fahrt wird gerade in eine Datei
  geschrieben ([Optionen, Fahrt aufzeichnen](optionen.md#karteneinstellungen)).
- **Entfernungen** überall gleich: unter 1 km in Metern auf 10 m gerundet
  („350 m“), bis 10 km mit einer Nachkommastelle („3,2 km“), darüber ganze
  Kilometer („498 km“). Das Dezimalzeichen folgt der Sprache (Englisch,
  Chinesisch, Japanisch: Punkt).
- **ABBRECHEN** (roter Knopf rechts unten) löscht die Route.
- **Von der Route abgekommen:** Liegt das Auto drei Positionen hintereinander
  mehr als 50 m neben der Route oder fährt es mehr als 120° gegen sie, berechnet
  CarNine die Route zum selben Ziel von der aktuellen Position aus neu. Die
  neue Route beginnt möglichst in Fahrtrichtung, schickt also nicht erst zum
  Wenden zurück; nur wo keine Straße in Fahrtrichtung passt (Sackgasse), kann
  sie mit einer Wendung beginnen. Bis sie da ist, bleibt die alte stehen.
  Fährt das Auto vorher von selbst zurück auf die alte Route, gilt diese
  wieder.
  - Höchstens alle 15 s, nach einem Fehler (z. B. Routing nicht erreichbar)
    erst nach 30 s, dann 60 s. Im Stand und nach der Ankunft wird nicht neu
    berechnet, im Replay nie.
  - Die Abbiegekarte oben links zeigt dazu einen Hinweis, **statt** der nächsten
    Abbiegung (die gehört zur alten Route und wäre falsch):
    - **Route wird neu berechnet …** (zwei kreisende Pfeile, türkis) während der Berechnung.
    - **Route verlassen – Navigation nicht erreichbar** (Warnsymbol, rot), wenn
      das Auto neben der Route ist und die Berechnung nicht klappt, z. B. weil
      der Routing-Dienst fehlt. Die alte Route bleibt stehen. Die Karte
      versucht es weiter, nach 30 s, dann 60 s.
    - Ist die neue Route da, steht wieder die nächste Abbiegung auf der Karte,
      und die Linie und die Werte unten springen auf die neue Route.
    - Solange die neue Berechnung noch nicht begonnen hat (die 15 s Pause), steht
      noch die Abbiegung. Gesprochen wird „Die Route wird neu berechnet.“
- **Beschriftung:** Mit der Fahrtrichtung oben dreht sich die Karte, und die
  Straßen- und Ortsnamen drehen mit. Sie stehen nie auf dem Kopf, höchstens
  etwas schräg, weil die Karte für die Beschriftung in 45°-Schritten neu
  gezeichnet wird (flutter_local_map #1).

  ![Navigationsmodus mit gedrehter Karte, Fahrtrichtung oben: der Straßenname an der Route steht schräg, aber nicht kopfüber](bilder/karte-mitdrehen.png)

Die Fahranweisungen erscheinen in der unter [Optionen → Darstellung & Sprache](optionen.md#darstellung--sprache)
gewählten Sprache.


## Verkehr auf der Route

Nur wenn unter **Optionen → Karteneinstellungen → Karte** die
**Verkehrsmeldungen (Internet)** eingeschaltet sind und eine Route besteht
(#179). Die Meldungen kommen von der Autobahn GmbH, also nur für Autobahnen,
und werden alle 5 Minuten neu geholt.

- **Auf der Route:** Staus und Sperrungen färben die Linie ein: gelb
  (zähfließend), orange (Stau oder ab 5 Minuten Verlust), rot (ab 15 Minuten
  Verlust oder Stillstand),
  dunkelrot (gesperrt). Baustellen und Warnungen stehen als Symbole an der
  Route.
- **Ankunft und Dauer** in der Leiste unten rechnen die Verzögerung schon
  ein. Unter der Ankunft steht dann orange, wie viel es ausmacht, z. B.
  „+12 min Stau“. Dasselbe steht auf der Startseite in der Kachel Navigation.
- **Über der Leiste**, bündig mit ihrem linken Ende, steht der nächste Stau
  oder die nächste Sperrung vor einem, mit einem Punkt in der Farbe der
  Linie: „Stau in 4,2 km · 3,1 km lang · +8 min“ (ohne Angabe der Quelle
  fehlt der Verlust), „Sperrung in 4,2 km“, im Stau „Im Stau, noch 1,2 km“.
  Der Hinweis kommt erst, wenn man nah genug ist, um noch über eine
  Ausfahrt auszuweichen: bei einem Stau ab 10 km plus seiner Länge davor
  (3 km Stau ab 13 km, höchstens ab 25 km), bei einer Sperrung ab 25 km,
  bei zähfließendem Verkehr erst ab 3 km. Die Farbe auf der Linie und die
  Verzögerung bei der Ankunft gibt es schon vorher.
- Ohne Schalter, ohne Route oder ohne Meldung ändert sich an der Karte nichts.

## Sprachansagen

Während der Navigation sagt CarNine die Abbiegungen an, zum Beispiel
„In 300 Metern rechts auf Bahnhofstraße abbiegen. Dann weiter auf L 3195.“
und an der Kreuzung „Rechts auf Bahnhofstraße abbiegen.“ Die Stimme entsteht
im Gerät selbst, Internet braucht es dafür nicht.

- **Wann:** unter 80 km/h einmal 300 m vor der Abbiegung, ab 80 km/h bei
  1 km und 400 m, dazu kurz vor der Abbiegung selbst. Vor dem Ziel „In 300
  Metern erreichen Sie Ihr Ziel.“, am Ziel etwa „Sie haben Ihr Ziel
  erreicht.“
- **Spurhinweise:** Bei mehreren Spuren sagt CarNine mit der Vorankündigung,
  welche Spur man nehmen soll, zum Beispiel „In 300 Metern rechts halten auf
  B 8. Die rechten vier Spuren benutzen.“ Das gibt es nur, wenn die Karte
  es eindeutig weiß, sonst kommt die Ansage ohne den Satz. Möglich sind „Die
  rechte/linke Spur“, „Die rechten/linken zwei Spuren“, „Die mittlere Spur“,
  „Die mittleren Spuren“ und „Die zweite Spur von links“ (oder von rechts).
  Ab Werk sind sie an. Abschalten kann man sie unter **Optionen →
  Karteneinstellungen → Ansagen** mit
  [Spurhinweise ansagen](optionen.md#karteneinstellungen). Ein- oder Ausschalten gilt ab der
  nächsten Route.
- **Neu berechnen:** Kommt das Auto von der Route ab, sagt CarNine einmal „Die
  Route wird neu berechnet.“
- Im Stand und neben der Route gibt es keine Ansagen. Jede Ansage kommt
  höchstens einmal.
- **Musik:** Während einer Ansage wird die Musik leiser und danach wieder
  lauter. Pausierte Musik bleibt still.
- **Nur auf Deutsch:** Ansagen gibt es nur, wenn die Oberfläche auf Deutsch
  steht ([Optionen → Darstellung & Sprache](optionen.md#darstellung--sprache)).
  In jeder anderen Sprache bleibt die Navigation stumm. Wer während einer
  Fahrt auf Deutsch umstellt, hört bis zur nächsten Routenberechnung ein
  Gemisch aus Deutsch und der vorigen Sprache; ein neues Ziel behebt das.
- **Ein- und ausschalten**, die Lautstärke und wie leise die Musik wird, stellt man
  unter [Optionen → Karteneinstellungen](optionen.md#karteneinstellungen) ein.
  Ab Werk sind die Ansagen an, mit voller Lautstärke, und die Musik geht auf
  30 %.

## Wo bin ich?

Ohne Route steht unten links, wo das Auto ist: **Straße, Ort (Ortsteil)**,
z. B. „Willy-Brandt-Platz, Braunschweig (Bebelhof)“ oder auf dem Land
„L 3195, Rabenstein“. Die Straße ist bei Autobahnen und Landstraßen oft nur die
Nummer („A 66, Salmünster“, siehe Bild oben). Der Ortsteil in Klammern kommt
nur dazu, wenn einer nahe liegt und anders heißt als der Ort: ein Stadtteil
bis 1,5 km, ein Bezirk bis 2 km, ein Viertel bis 800 m, eine Nachbarschaft bis
500 m. Der Text wird nach je 25 m Fahrt erneuert. Auf freiem Feld fehlt die Straße; weiß das Backend an der
Stelle nichts, verschwindet der Hinweis. Mit einer Namensdatenbank von vor
September 2026 gibt es ihn gar nicht (und die Suche zeigt keinen Ort).

## Replay statt GPS

Auf dem Test-Pi liefert das Backend meist eine aufgezeichnete Tour statt
echtem GPS. Angezeigt wird das nirgends. Im Replay lädt die Karte die Route der
Aufzeichnung selbst und schaltet den Navigationsmodus ein; die Tour beginnt
nach dem Ende von vorn.

- **ABBRECHEN** gilt bis zum Ende der laufenden Runde. Beginnt die Tour von
  vorn, lädt die Karte die Route wieder, mit Folgen und Fahrtrichtung oben wie
  beim ersten Mal. Ein Backend-Neustart bringt sie ebenfalls zurück, auch wenn
  vorher abgebrochen wurde.
- Hat das Backend einen Namen für das Ende der Tour (`replay_destination_name`,
  siehe [Messe-Modus](verhalten.md#messe-modus)), steht er im Suchfeld wie ein
  gewähltes Ziel, mit **X** zum Löschen. Ins Feld tippen öffnet nur die
  Tastatur, eine Suche beginnt erst mit dem ersten getippten Zeichen (#211).
  Im **Messe-Modus** ist das Feld gesperrt, solange die Tour fährt (#174): Es
  steht grau mit einem Schloss da, ohne **X**, und öffnet keine Tastatur. Ein
  Tipp darauf zeigt für ein paar Sekunden „Im Messe-Modus sind keine eigenen
  Ziele möglich.“ **ABBRECHEN** bleibt.
  Nach **ABBRECHEN** ist das Feld wieder leer. Eine selbst gewählte Route bleibt, wenn das Backend neu startet.
- Fehlt die Tour oder liefert das Backend keine Route, fragt die Oberfläche in
  wachsenden Pausen wieder nach (3, 6, 15, 30, danach alle 60 Sekunden) und
  schreibt den Grund nur einmal ins Log. Mit einer neuen Runde oder einem
  Neustart des Backends versucht sie es sofort wieder.
- Erst ohne Route erscheint unten links der Standort (siehe oben).
