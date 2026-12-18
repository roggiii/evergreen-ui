# UI-Design

Regeln für die Oberfläche (`crates/ui`). Wer etwas Neues baut, hält sich daran; wer eine Regel
ändert, ändert sie auch hier.

## Sprache

- Die Oberfläche ist deutsch.

## Aufbau

- Das Fenster hat keine Titelleiste von Windows; das Programm zeichnet seine eigene
  (`show_title_bar`, 32 hoch): links Icon und Name, rechts der Link „GitHub“ (öffnet
  `github.com/<UPDATE_REPO>`) und dann Minimieren, Maximieren, Schließen. Ziehen verschiebt das
  Fenster, Doppelklick maximiert.
- Von oben nach unten: Titelleiste, Menüleiste („Datei“, „Einstellungen“), Ribbon, Inhalt, Statuszeile.
- Ribbon-Knöpfe sind 54 hoch, mit gezeichnetem blauem Icon über dem Namen (`widgets.rs`).
  Zusammengehöriges steht nebeneinander, Gruppen trennt ein Strich.
- Die Statuszeile hat eine feste Höhe. Ganz rechts steht die Version; wartet ein Update, steht
  dort stattdessen der Knopf dafür.
- Unten rechts läuft das Männchen (`mascot.rs`). Klicks gehen durch es hindurch.
- Fenster: Start 1400 × 860, mindestens 640 × 500 (`main.rs`).

## Menüs

- Alle Menüs der Menüleiste **und ihre Untermenüs** sind gleich breit: `MENU_WIDTH` (380).
  Jedes `menu_button` beginnt mit `ui.set_width(MENU_WIDTH);`, auch ein Untermenü, denn es
  übernimmt die Breite nicht von selbst.
- Ein Eintrag, der etwas auslöst, schließt das Menü (`ui.close()`).
- Ein Bereich, dessen Inhalt wechselt, bekommt eine feste Höhe, damit das Menü nicht springt
  (`UPDATES_HEIGHT`).

## Farben und Formen

- Blau `BLUE` für Auswahl, Links und den Hauptbutton; weiße Schrift darauf.
- Ecken mit Radius 4, Button-Innenabstand 10 × 4, Abstand zwischen Elementen 8 × 5
  (`style.rs`).
- Hell und Dunkel müssen beide funktionieren: Farben aus `ui.visuals()` nehmen, wo es geht.

## Fenster

- Fragen und Dialoge sind `egui::Modal`. Esc und ein Klick daneben brechen ab.
- Ein Fenster, das von selbst aufgeht (Update), legt sich nicht über eine offene Frage.
- Buttons stehen unten rechts: Hauptbutton links von den anderen, „Später“ bzw. Abbrechen ganz
  rechts.

## Fortschritt

- Schmaler eckiger Balken (4 hoch), darüber links was passiert („Lädt 7,2 MB von 11,7 MB“),
  rechts die Prozent. Ist die Größe unbekannt, läuft ein Stück über den Balken.

## Debug

- Ein Debug-Build zeigt oben rechts groß „DEBUG“. Ein Schild für Test oder Produktiv gibt es nicht.
- Alles zum Ausprobieren (Update simulieren) steht unter
  „Einstellungen → Debug“ in `debug_menu.rs`. Das Modul gibt es nur im Debug-Build
  (`#[cfg(debug_assertions)]`).
