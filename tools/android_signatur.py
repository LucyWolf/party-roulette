"""Trägt die Release-Signatur in das von `tauri android init` erzeugte Gradle-Skript ein.

Das Android-Projekt wird im Workflow jedes Mal frisch erzeugt, deshalb steht die
Signatur nicht dauerhaft im Repo. Ohne sie wäre die APK unsigniert und ließe sich
nicht installieren; mit wechselndem Schlüssel ginge kein Update über eine alte Fassung.
"""
import pathlib
import sys

f = pathlib.Path(sys.argv[1])
s = f.read_text()
assert 'signingConfigs' not in s, 'schon eingetragen'
assert s.count('android {') == 1 and s.count('getByName("release") {') == 1, 'Aufbau unbekannt'
s = 'import java.io.FileInputStream\n' + s
s = s.replace('android {', '''android {
    signingConfigs {
        create("release") {
            val p = Properties()
            p.load(FileInputStream(rootProject.file("keystore.properties")))
            keyAlias = p["keyAlias"] as String
            keyPassword = p["password"] as String
            storeFile = file(p["storeFile"] as String)
            storePassword = p["password"] as String
        }
    }''', 1)
s = s.replace('getByName("release") {', 'getByName("release") {\n            signingConfig = signingConfigs.getByName("release")', 1)
f.write_text(s)
print('Signatur eingetragen')
