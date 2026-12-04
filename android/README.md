# Reborn 338 — Android (APK híbrido, v1)

Versão MISTA, por decisão do dono (04/12/2026): o app web publicado dentro
de uma casca nativa Android (WebView), distribuído como APK para instalar
direto no celular. Nem PWA pura, nem nativo completo agora — híbrido. O app
nativo completo (eframe/NDK) fica para depois (Fase 9 do ROADMAP).

## O que é

- `app/` — um app Android mínimo (Java, sem Kotlin): uma `Activity` com
  `WebView` em tela cheia que carrega o app publicado. Sem motor de áudio
  nativo: o som sai do próprio app web (AudioWorklet) pela WebView.
- A URL força `?skin=modern`: o padrão do código é Modern, mas um tema
  gravado ou uma URL `?skin=classic` pode deixar a skin clássica ativa; o
  APK sempre abre a moderna.
- O modo foco (dois toques num módulo) é o do próprio app web — a WebView
  repassa os toques sem tocar neles.
- Ícone do app: a fênix (`site/img/icon-fenix.webp`), gerada para as
  densidades `mipmap-*` + ícone adaptativo.

## Build (reproduzível)

Pré-requisitos (os comandos que instalam tudo nesta VM):

```sh
sudo apt-get update && sudo apt-get install -y openjdk-17-jdk
# Android SDK command-line tools em $ANDROID_HOME/cmdline-tools/latest
curl -sL -o cmdline-tools.zip \
  https://dl.google.com/android/repository/commandlinetools-linux-11076708_latest.zip
unzip -q cmdline-tools.zip -d $ANDROID_HOME/cmdline-tools/tmp
mv $ANDROID_HOME/cmdline-tools/tmp/cmdline-tools $ANDROID_HOME/cmdline-tools/latest
yes | $ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager --licenses
$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager \
  "platform-tools" "platforms;android-34" "build-tools;34.0.0"
# Gradle 8.7 (o wrapper baixa sozinho; o binário direto serve para gerá-lo)
curl -sL -o gradle-8.7-bin.zip \
  https://services.gradle.org/distributions/gradle-8.7-bin.zip
unzip -q gradle-8.7-bin.zip -d $ANDROID_HOME/..
```

Build do APK debug (sideload, sem Play Store):

```sh
export ANDROID_HOME=$HOME/Android/Sdk   # ou o caminho do seu SDK
cd android
./gradlew assembleDebug
# APK: app/build/outputs/apk/debug/app-debug.apk
```

Versões: AGP 8.5.2, Gradle 8.7, compileSdk/targetSdk 34, minSdk 24
(Android 7.0+), JDK 17.

## Instalar no celular (sideload)

1. Copie `app/build/outputs/apk/debug/app-debug.apk` para o celular
   (USB, Drive, WhatsApp — qualquer meio).
2. No celular, toque no arquivo `.apk` e permita "Instalar apps
   desconhecidos" quando o Android pedir.
3. Abra o app **Reborn 338**: ele abre o app web em tela cheia, na skin
   moderna, com som. Precisa de internet — o app publicado é carregado da
   rede a cada abertura.
4. Para atualizar: instale o APK novo por cima (mesmo pacote
   `lab.esaaraujo.reborn338`, a versão sobe).

## Limitações conhecidas (v1)

- **Precisa de internet.** O bundle wasm NÃO vai embutido no APK; sem
  rede o app mostra a página de erro da WebView. O modo offline com o
  bundle embutido é follow-up registrado (ver `memory/state.md`).
- **Redesenho da Fase 1 entra junto na web e no APK.** A WebView carrega
  sempre o app publicado ao vivo, sem cópia congelada embutida — quando o
  redesenho (que não passou na QC) pousar no site, o APK acompanha
  automaticamente com o mesmo deploy. Por decisão do dono (04/12/2026).
- APK debug, sem assinatura de release e sem Play Store.
- Sem emulador/dispositivo nesta VM na v1: o APK é verificado por
  `aapt dump badging` + inspeção do manifest; a instalação e o primeiro
  uso no celular do dono ainda NÃO foram validados — validar após o
  primeiro build (ver `memory/state.md`).

## Follow-ups (não nesta v1)

- Bundle wasm embutido (modo offline) + atualização do bundle embutido.
- APK release assinado + publicação na Play Store.
- App nativo completo (eframe/NDK) — Fase 9.
