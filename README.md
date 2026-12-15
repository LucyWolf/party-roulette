# Party Roulette

Glücksrad für bis zu sechs Spieler, das ausgeloste Spieler über [OpenShock](https://openshock.org)
auslöst – als Ton, Vibration oder Schock. Läuft als Programm unter Linux und Windows und als
Android-App.

## Herunterladen und installieren

Unter [Releases](../../releases):

| System | Datei |
|---|---|
| Linux | `party-roulette-installer.desktop` doppelklicken (bei manchen Desktops erst „Ausführen erlauben"). Installiert nach `~/.local/share`, mit Menüeintrag; nochmal starten = aktualisieren oder entfernen. Alternativ die Varianten für Arch/Debian/Fedora oder direkt das `.AppImage`. |
| Windows | `party-roulette-setup.exe` |
| Android | `…_android.apk` (Installation aus unbekannten Quellen erlauben) |

## Updates

Die Versionsnummer steht oben neben dem Titel. Beim Start sucht die App nach einer neuen Fassung
(oder per Knopf unter *Einstellungen*):

- **Linux (AppImage) und Windows**: „Jetzt installieren" lädt das signierte Update, ersetzt das
  Programm und startet es neu.
- **Android**: „Neue App herunterladen" öffnet die neue APK im Browser; drüberinstallieren,
  Einstellungen und Spieler bleiben erhalten.
- Die `.deb`-Fassung aktualisiert sich nicht selbst – dafür die neue `.deb` installieren.

## Bedienung

1. Im OpenShock-Konto einen API-Token mit der Berechtigung **`shockers.use`** anlegen.
2. Token eintragen, **Geräte einlesen**, unter *Spieler* jedem ein Gerät und eine Art zuweisen.
3. **Geräte scharf** einschalten. Ohne das ist alles nur Simulation.
4. Mitte antippen zum Würfeln, einen Spieler antippen für eine gezielte Auswahl.

**NOT-AUS** stoppt alle zugewiesenen Geräte und entschärft.

Die Grenzen, die im OpenShock-Konto für ein Gerät oder eine Freigabe eingestellt sind, gelten
immer zusätzlich – der OpenShock-Server kappt Stärke und Dauer darauf.

## Wenn ein Gerät nicht reagiert

Unter **Protokoll (Diagnose)** steht für jede Runde, wer dran war, ob gesendet wurde – und wenn
nicht, warum – und was der Server geantwortet hat. Der grüne/rote Punkt in der Spielerliste
zeigt, ob der Hub online ist; **Test** schickt einem Gerät eine kurze Vibration.

- *NICHT gesendet* → steht dabei, was fehlt (nicht scharf, kein Gerät, pausiert …).
- *angenommen (HTTP 200)*, aber nichts passiert → der Server hat den Befehl weitergegeben;
  dann liegt es am Hub oder an der Funkstrecke zum Gerät.
- *HTTP 4xx* → der Server hat abgelehnt, der Grund steht dahinter.

## Bauen

Tauri 2. Tag `vX.Y.Z` pushen (muss zu `package.json`, `src-tauri/Cargo.toml` und `VERSION` in
`src/index.html` passen), der Workflow baut alle Fassungen und hängt sie ans Release.
Secrets: `ANDROID_KEYSTORE` (base64) und `ANDROID_KEY_PASSWORD` für die APK,
`TAURI_SIGNING_PRIVATE_KEY` und `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` für die Update-Signatur.
Geht einer dieser Schlüssel verloren, lassen sich vorhandene Installationen nicht mehr
aktualisieren.

## Lizenz

MIT
