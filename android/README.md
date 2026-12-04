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

Sem Gradle: nesta VM o Gradle não funciona — o daemon dele fala com o
cliente por TCP em 127.0.0.1 e o sandbox intercepta o TCP de processos
JVM ("muse: Other TCP ...", tag 109 no protocolo do daemon); a saída é
sempre "Could not receive a message from the daemon", mesmo com
`--no-daemon`. O build é manual, só com ferramentas de arquivo (aapt2,
javac, d8, zipalign, apksigner) — ver `build-apk.sh`.

```sh
export JAVA_HOME=$HOME/Android/jdk-17 ANDROID_HOME=$HOME/Android/Sdk
cd android
sh build-apk.sh
# APK: app/build/outputs/apk/debug/app-debug.apk
```

Pré-requisitos (o que funcionou de fato nesta VM — o `apt-get update`
travou 6+ min sem sair do lugar e o `sdkmanager` falha no proxy de
egresso, `HttpURLConnection.doTunneling`):

```sh
# JDK 17 Temurin (o apt não instalou; download direto funciona)
curl -sL -o jdk17.tar.gz \
  "https://api.adoptium.net/v3/binary/latest/17/ga/linux/x64/jdk/hotspot/normal/eclipse"
mkdir -p $HOME/Android/jdk-17
tar -xzf jdk17.tar.gz -C $HOME/Android/jdk-17 --strip-components=1
# Pacotes do SDK com curl (o sdkmanager não passa pelo proxy) + unzip à
# mão em $ANDROID_HOME (os zips trazem um diretório extra no topo —
# mover o conteúdo um nível acima):
#   platforms;android-34 -> platform-34-ext12_r01.zip
#   build-tools;34.0.0   -> build-tools_r34-linux.zip
#   platform-tools       -> platform-tools_r37.0.3-linux.zip
# Proxy sem autenticação para downloads (se algum dia o Gradle voltar):
#   ~/.gradle/gradle.properties com systemProp.http(s).proxyHost=Port
```

Versões: build-tools 34.0.0, compileSdk/targetSdk 34, minSdk 24
(Android 7.0+), JDK 17 Temurin. Sem AGP/Gradle neste build.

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
