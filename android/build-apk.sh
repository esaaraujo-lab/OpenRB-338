#!/bin/sh
# Build do APK debug do Reborn 338 SEM Gradle.
#
# Por que sem Gradle: nesta VM o Gradle não funciona — o daemon dele fala
# com o cliente por TCP em 127.0.0.1 e o sandbox intercepta o TCP de
# processos JVM ("muse: Other TCP ...", tag 109 no protocolo do daemon).
# A saída é sempre "Could not receive a message from the daemon", mesmo
# com --no-daemon. O build manual abaixo usa só ferramentas de arquivo
# (aapt2, javac, d8, zipalign, apksigner), que funcionam.
#
# Duas variantes, uma só fonte (MainActivity.java decide pelo pacote):
#   sh android/build-apk.sh          # online:  lab.esaaraujo.reborn338,
#                                    #   carrega o site ao vivo, sempre atualizado,
#                                    #   precisa de internet
#                                    #   saída: app/build/outputs/apk/debug/app-debug.apk
#   sh android/build-apk.sh offline  # offline: lab.esaaraujo.reborn338.offline,
#                                    #   "Reborn 338 Offline", com o app web embutido
#                                    #   (dist/web, de scripts/build-web.sh) em
#                                    #   assets/web; abre sem internet, mas o app
#                                    #   fica congelado no build — um deploy da web
#                                    #   não o atualiza, só um APK novo
#                                    #   saída: app/build/outputs/apk/debug/app-debug-offline.apk
# As duas podem ficar instaladas lado a lado (pacotes distintos).
# A variante offline exige o build web pronto: rode scripts/build-web.sh
# (com --index, para a coleção listar offline) antes dela.
#
# Pré-requisitos (ver android/README.md): JDK 17 em $JAVA_HOME,
# Android SDK em $ANDROID_HOME (platforms;android-34, build-tools;34.0.0).
# Uso: sh android/build-apk.sh [online|offline]
set -e
cd "$(dirname "$0")"

VARIANT="${1:-online}"
case "$VARIANT" in
    online)  PKG="lab.esaaraujo.reborn338"; OUT="app-debug.apk" ;;
    offline) PKG="lab.esaaraujo.reborn338.offline"; OUT="app-debug-offline.apk" ;;
    *) echo "usage: sh android/build-apk.sh [online|offline]" >&2; exit 2 ;;
esac

JAVA_HOME="${JAVA_HOME:-$HOME/Android/jdk-17}"
ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/Sdk}"
BT="$ANDROID_HOME/build-tools/34.0.0"
export PATH="$JAVA_HOME/bin:$PATH"

rm -rf app/build/manual
mkdir -p app/build/manual/gen app/build/manual/classes app/build/manual/dex \
    app/build/outputs/apk/debug

# O manifest do repo não tem package (o AGP tira do namespace); o aapt2
# precisa dele — gera uma cópia com o package injetado, sem tocar o original.
sed "s|<manifest |<manifest package=\"$PKG\" |" \
    app/src/main/AndroidManifest.xml > app/build/manual/AndroidManifest.xml

# A variante offline troca o nome do app e embute o build web: o aapt2
# compila uma cópia dos recursos com o app_name trocado (o res do repo
# fica intacto) e os arquivos de dist/web vão para assets/web.
if [ "$VARIANT" = offline ]; then
    [ -d ../dist/web ] || { echo "offline: rode scripts/build-web.sh antes (falta ../dist/web)" >&2; exit 1; }
    cp -r app/src/main/res app/build/manual/res
    sed -i 's|<string name="app_name">[^<]*</string>|<string name="app_name">Reborn 338 Offline</string>|' \
        app/build/manual/res/values/strings.xml
    RES=app/build/manual/res
    mkdir -p app/build/manual/assets/web
    cp -r ../dist/web/. app/build/manual/assets/web/
else
    RES=app/src/main/res
fi

"$BT/aapt2" compile --dir "$RES" -o app/build/manual/compiled.zip
"$BT/aapt2" link -I "$ANDROID_HOME/platforms/android-34/android.jar" \
    --manifest app/build/manual/AndroidManifest.xml \
    --version-code 3 --version-name 1.0.2 \
    --min-sdk-version 24 --target-sdk-version 34 \
    -o app/build/manual/app.unaligned.apk \
    --java app/build/manual/gen app/build/manual/compiled.zip --auto-add-overlay

"$JAVA_HOME/bin/javac" -encoding UTF-8 \
    -cp "$ANDROID_HOME/platforms/android-34/android.jar" \
    -d app/build/manual/classes \
    $(find app/build/manual/gen -name "*.java") \
    app/src/main/java/lab/esaaraujo/reborn338/MainActivity.java

"$BT/d8" --lib "$ANDROID_HOME/platforms/android-34/android.jar" \
    --output app/build/manual/dex \
    $(find app/build/manual/classes -name "*.class")

# classes.dex e, na variante offline, os arquivos de assets/web entram no
# APK ainda desalinhado: o zipalign depois alinha tudo antes da assinatura.
python3 -c "
import os, zipfile
z = zipfile.ZipFile('app/build/manual/app.unaligned.apk', 'a')
z.write('app/build/manual/dex/classes.dex', 'classes.dex')
assets = 'app/build/manual/assets'
if os.path.isdir(assets):
    for root, dirs, files in os.walk(assets):
        dirs.sort()
        for f in sorted(files):
            p = os.path.join(root, f)
            z.write(p, os.path.relpath(p, 'app/build/manual'))
z.close()
"

"$BT/zipalign" -f 4 app/build/manual/app.unaligned.apk app/build/manual/app.aligned.apk
[ -f debug.keystore ] || "$JAVA_HOME/bin/keytool" -genkeypair \
    -keystore debug.keystore -storepass android -keypass android \
    -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Reborn 338" -noprompt
"$BT/apksigner" sign --ks debug.keystore --ks-pass pass:android \
    --key-pass pass:android \
    --out "app/build/outputs/apk/debug/$OUT" \
    app/build/manual/app.aligned.apk
"$BT/apksigner" verify "app/build/outputs/apk/debug/$OUT"
ls -la "app/build/outputs/apk/debug/$OUT"
