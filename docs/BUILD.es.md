# Compilar Spam to Sats por plataforma

Ejecuta los comandos desde la raíz del repositorio, donde está `Cargo.toml`. Usa una instalación de Rust con `cargo` y `rustup` disponibles. Los scripts leen `target/` y `core/target/`: conserva esas rutas predeterminadas de Cargo.

| Destino | Qué genera el repositorio | Estado comprobado |
|---|---|---|
| Escritorio Linux y Windows (`x86_64`) | Ejecutable único autónomo (`spam-to-sats` y `Spam-to-Sats.exe`) con recursos integrados | Compilado en Linux x86-64 (nativo + cruzado a Windows PE32+); humo headless, renderizado y audio verificados. |
| Android arm64, Android 8 o superior | APK firmada | Compilada en Linux x86-64; firma y JNI verificados. Sin prueba en un teléfono físico. |
| Navegador, también en ordenadores | WebAssembly, JavaScript y archivos estáticos | Compilada en Linux; campaña completa comprobada en Chrome. |
| iOS | Un controlador Swift para alojar la web en `WKWebView` | Experimental: no hay proyecto Xcode completo ni compilación iOS verificada. |
| Inscripción Bitcoin | Fragmentos del módulo y cargador HTML | Empaquetado y carga comprobados localmente. No publicado en Bitcoin ni probado en un explorador real. |
| QA JNI en escritorio | Herramientas de pruebas JNI y capturas | QA en Linux (`qa/desktop/`). |

## Escritorio nativo (Linux y Windows)

`desktop/` genera un único binario autónomo por sistema (`spam-to-sats` en Linux y `Spam-to-Sats.exe` en Windows) sin WebView, sin Electron y sin carpetas externas: integra `core.wasm`, las cinco fuentes `.ttf`, los efectos `.wav`, el sonido ambiente `.ogg`, `music.m4a` y las 90 pistas de narración `.ogg` (español e inglés).

### Compilar para tu propio sistema (Linux o Windows)

```sh
rustup target add wasm32-unknown-unknown
(cd core && cargo build --release --target wasm32-unknown-unknown --features host_hash)
cp core/target/wasm32-unknown-unknown/release/atlas_core.wasm android/assets/core.wasm

cargo build --release --manifest-path desktop/Cargo.toml
```

- En **Linux** solo hace falta Rust y `gcc`/`cc` (no requiere instalar paquetes `-dev` de X11, Wayland, GTK ni audio: carga dinámicamente `libX11`, `libwayland-client`, `libpulse-simple` o `libasound` en tiempo de ejecución).
- En **Windows** solo hace falta Rust; el `.exe` resultante usa únicamente DLLs nativas del sistema (`user32`, `gdi32`, `winmm`, `comdlg32`, `shell32`).

### Empaquetar Linux + Windows desde Linux

`desktop/build.sh` compila `core.wasm`, pasa la prueba de humo headless y empaqueta ambos sistemas en `out/desktop/`:

```sh
rustup target add wasm32-unknown-unknown x86_64-pc-windows-gnu

# Opción A: con mingw-w64 instalado (sudo apt install mingw-w64 zip)
bash desktop/build.sh

# Opción B: sin permisos root usando Zig portable (además enlaza Linux contra glibc 2.28)
ATLAS_ZIG=/ruta/a/zig bash desktop/build.sh
```

También admite `bash desktop/build.sh --linux`, `bash desktop/build.sh --windows` y `ATLAS_FEATURES=no_donations bash desktop/build.sh`. Las partidas se guardan en `~/.local/share/spam-to-sats/` (Linux), `%APPDATA%\SpamToSats\` (Windows) o en `./saves/` junto al ejecutable para modo portable. Más detalles en [BUILD-DESKTOP.md](BUILD-DESKTOP.md).

## Web y ordenadores

Necesitas Rust, Bash y las utilidades habituales de una consola Linux. Para el servidor de ejemplo, Python 3. Node solo se necesita para la prueba opcional. En Windows puedes utilizar un entorno Linux como WSL; no se incluye un script nativo de PowerShell. La ejecución desde macOS y otros navegadores no se ha verificado en esta revisión.

```sh
rustup target add wasm32-unknown-unknown
bash web/build.sh
python3 -m http.server -d out/web 8080
```

Abre `http://localhost:8080`. El resultado está en `out/web/`; no abras `index.html` mediante `file://`. Para alojarlo en una web, sirve toda esa carpeta por HTTP/HTTPS, manteniendo juntos `atlas.js` y `hash_atlas.wasm`.

Prueba opcional del host JavaScript y el módulo:

```sh
node web/test/run.js out/web/hash_atlas.wasm
```

Para compilar solo un idioma:

```sh
ATLAS_FEATURES=only_es bash web/build.sh
# O, para inglés:
ATLAS_FEATURES=only_en bash web/build.sh
```

El navegador ejecuta el mismo juego Rust compilado a WebAssembly; la APK no se convierte ni se emula. JavaScript dibuja sus pantallas en un canvas, recibe los toques y guarda la partida en `localStorage`. El juego ofrece exportación manual; si el navegador impide guardar, muestra un aviso y rechaza importaciones hasta que el almacenamiento funcione. Más detalles en [BUILD-WEB.md](BUILD-WEB.md).

## Android

La compilación completa está comprobada en Linux x86-64. Necesitas:

- Rust con los destinos `aarch64-linux-android` y `wasm32-unknown-unknown`.
- JDK 17 o superior: `java`, `javac` y `keytool` en `PATH`.
- Android NDK r27c, SDK plataformas 35 y 30, y build-tools 35.0.0.
- `clang`, `ld.lld`, `aapt`, `zipalign` y `zip`. En Linux x86-64 se pueden usar los binarios del NDK y de build-tools que aparecen en el ejemplo.

Sustituye las dos rutas de ejemplo por tu SDK y tu carpeta privada de firma:

```sh
rustup target add aarch64-linux-android wasm32-unknown-unknown
export ATLAS_SDK="/ruta/al/Android/Sdk"
export ATLAS_NDK="$ATLAS_SDK/ndk/27.2.12479018/toolchains/llvm/prebuilt/linux-x86_64"
export ATLAS_JAR_JAVAC="$ATLAS_SDK/platforms/android-35/android.jar"
export ATLAS_JAR_AAPT="$ATLAS_SDK/platforms/android-30/android.jar"
export ATLAS_D8="$ATLAS_SDK/build-tools/35.0.0/lib/d8.jar"
export ATLAS_APKSIGNER="$ATLAS_SDK/build-tools/35.0.0/lib/apksigner.jar"
export PATH="$ATLAS_NDK/bin:$ATLAS_SDK/build-tools/35.0.0:$PATH"
export ATLAS_KEYDIR="/ruta/privada/fuera-del-repositorio"
bash build.sh
```

El resultado es `out/Spam-to-Sats-<version>.apk`; el nombre toma `versionName` de `android/AndroidManifest.xml`. Aumenta `versionCode` al distribuir una actualización. El script compila el núcleo, ejecuta pruebas, genera la biblioteca arm64, compila Java, crea el DEX, empaqueta y firma. No usa Gradle.

Para actualizar una instalación existente, la carpeta `ATLAS_KEYDIR` debe contener **la misma clave original**: `hash-atlas-2.jks`, alias `atlas2`, y el archivo `password`. Si no encuentra la clave, el script genera una nueva y esa APK no podrá actualizar la instalación original. Las claves y contraseñas no se incluyen en Git ni en los entregables públicos.

Comprobar e instalar la APK generada:

```sh
java -jar "$ATLAS_APKSIGNER" verify --verbose --print-certs out/Spam-to-Sats-1.0.19.apk
adb install -r out/Spam-to-Sats-1.0.19.apk
```

`adb` es opcional; también puedes copiar la APK al teléfono y abrirla allí. Cambia el nombre del archivo en esos comandos si has cambiado `versionName`.

El script también contempla Linux arm64 con herramientas nativas adecuadas. Sus rutas de runtime y archivos `.so` son específicas de Linux: no se afirma compatibilidad directa con una consola macOS o Windows. Guía completa en [BUILD-ANDROID.md](BUILD-ANDROID.md).

## iOS

No se genera una IPA con los scripts de este repositorio. Existe un adaptador en [`ios/HashAtlas/GameViewController.swift`](../ios/HashAtlas/GameViewController.swift) que intenta cargar la versión web dentro de `WKWebView` mediante el esquema local `atlas://`.

1. Con Rust y el destino `wasm32-unknown-unknown` instalados, ejecuta `bash ios/build.sh` desde la raíz del repositorio. Los recursos para iOS se generan en `out/ios/web/`.
2. En un Mac con Xcode, crea un proyecto de aplicación iOS en Swift.
3. Añade la carpeta `web` de `out/ios/web/` al bundle como **folder reference**, conservando su estructura y su nombre `web`. Si ya habías añadido `out/web/`, sustituye esa referencia por la carpeta de iOS.
4. Añade `GameViewController.swift` y configúralo como controlador inicial.
5. Configura la firma y el destino iOS, compila y prueba primero en simulador y después en dispositivo.

El script activa la opción de compilación Rust `ios_app`, que incluye `no_donations`: la dirección, el QR, el botón de donaciones y sus acciones quedan excluidos del módulo WASM para iOS. Android también se compila con `no_donations`. Solo la web normal (`out/web/`) conserva las donaciones, incluso al abrir esa web en Safari.

Es un punto de partida sin verificar, no un port terminado. Hay que comprobar arranque de WASM, audio, guardado/importación/exportación, enlaces externos y áreas seguras de la pantalla. El repositorio no contiene un `.xcodeproj`, una configuración de firma Apple ni una IPA. Los detalles de integración están en [BUILD-IOS.md](BUILD-IOS.md). También se puede abrir la versión alojada por HTTPS en Safari, cuyo comportamiento no se ha probado aquí.

## Paquete para inscripciones Bitcoin

Necesitas Rust con el destino WASM, Python 3 y el ejecutable `brotli` en `PATH`. Estos comandos solo generan archivos locales:

```sh
rustup target add wasm32-unknown-unknown
python3 tools/inscribe_pack.py
node web/test/run.js out/inscription/chunk-*.bin
# Juego completo: conserva idiomas, voces, sonidos y fuentes originales.
python3 tools/inscribe_pack.py --complete
```

El resultado aparece en `out/inscription/`: `chunk-N.bin`, `loader.html`, `single.html` y `REPORT.txt`. El informe indica cuántos fragmentos produjo esta compilación y sus tamaños. El paquete elimina fuentes y audio para reducir el tamaño.

La opción `--complete` genera aparte `out/inscription-complete/`, con el HTML autocontenido, su versión comprimida con Brotli y un manifiesto de los recursos originales. No recorta contenido ni calidad; el informe mide si cabe, sin garantizarlo. Un archivo completo puede necesitar varias inscripciones enlazadas, cuyo empaquetado aún no genera esta opción.

Para comprobar cualquiera de los HTML, sirve su carpeta por HTTP. El `loader.html` reducido conserva marcadores para los identificadores de inscripción: no funcionará en un explorador hasta sustituirlos por los identificadores reales. Empaquetar no publica nada ni gasta bitcoin. Los límites y las diferencias entre ambas variantes están en [INSCRIPTION.md](INSCRIPTION.md); no se ha probado el despliegue en un explorador real.

## Pruebas y capturas en escritorio

Estas herramientas de desarrollo están verificadas en Linux y necesitan Rust, JDK 17 o superior y las dependencias de dibujo Java del sistema. No crean un juego nativo instalable para Windows, macOS o Linux.

```sh
rustup target add wasm32-unknown-unknown
cargo build --manifest-path core/Cargo.toml --release --target wasm32-unknown-unknown --features host_hash
cp core/target/wasm32-unknown-unknown/release/atlas_core.wasm android/assets/core.wasm
cargo test --manifest-path core/Cargo.toml --release -- --test-threads=1
cargo test --release --lib --tests -- --test-threads=1
python3 qa/test_java_build.py
bash qa/desktop/run.sh es
```

La última orden ejecuta JNI y genera capturas en `out/previews/`. Para la aplicación nativa de escritorio, véase la sección [Escritorio nativo (Linux y Windows)](#escritorio-nativo-linux-y-windows).

## Regenerar la narración (español e inglés)

Las 45 pistas en español (`android/assets/vo/es/*.ogg`) y las 45 en inglés (`android/assets/vo/en/*.ogg`) están codificadas en Opus mono (20 kbps) y generadas en local a partir de `src/cinema.rs` con [Qwen3-TTS](https://github.com/QwenLM/Qwen3-TTS) bajo licencia Apache 2.0 (véase `android/assets/vo/LICENSE-QWEN3-TTS.txt`). `tools/narrate.py` diseña voces sintéticas de narrador documental (`Qwen3-TTS-12Hz-1.7B-VoiceDesign`), sintetiza línea a línea con `Qwen3-TTS-12Hz-0.6B-Base`, comprueba la inteligibilidad con `openai/whisper-base`, mezcla el fondo ambiental con `ffmpeg` y escribe los tiempos exactos en `cues.json`. También admite `--engine piper` como alternativa ligera offline.

```sh
uv venv --python 3.12 ~/.cache/atlas-tts/venv
uv pip install --python ~/.cache/atlas-tts/venv/bin/python qwen-tts soundfile transformers
~/.cache/atlas-tts/venv/bin/python tools/narrate.py --engine qwen --lang all --codec opus --skip-existing
# Para regenerar solo una película concreta:
~/.cache/atlas-tts/venv/bin/python tools/narrate.py --engine qwen --lang es --only postage
```

Después de generar, ejecuta `python3 tools/vo_gain.py`. Baja 1 dB cada pista desde la cabecera Opus, sin volver a codificar, para que los picos que añade el codificador no saturen.

## Cambiar la dirección y el QR de donaciones

Edita `DONATION_BTC` en `src/data.rs` y actualiza la dirección escrita en ambos README. Después regenera y comprueba el QR desde la raíz del repositorio:

```sh
python3 -m pip install 'qrcode[pil]'  # solo para la herramienta de mantenimiento del QR
python3 tools/donation_qr.py
python3 tools/donation_qr.py --check
```

Versiona los dos archivos generados, `src/donation_qr.rs` y `docs/donation-qr.png`, junto con el cambio de dirección. Las compilaciones normales usan esos archivos y no necesitan los paquetes Python del QR. El código contiene `bitcoin:<dirección>` sin importe, siguiendo el [formato URI de BIP 321](https://bips.dev/321/).
