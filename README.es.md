# Spam to Sats

**La historia de Bitcoin jugada desde dentro: del correo basura a la prueba de trabajo, la minería y el consenso.**

![Spam to Sats — De Hashcash a Bitcoin: la historia de la minería, jugada](docs/screenshots/banner.png)

Un juego incremental con una campaña técnica: aprende por qué funciona el protocolo usando sus reglas, desde Hashcash en 1997 hasta el final de 2026.

<p align="center">
  <img src="docs/screenshots/hashcash-mailroom.png" alt="Sellado de correos con Hashcash" width="240" />
  <img src="docs/screenshots/mining-blocks.png" alt="Minería de bloques con visualización real de SHA-256d" width="240" />
  <img src="docs/screenshots/network-telemetry.png" alt="Telemetría de red, dificultad y hashrate" width="240" />
</p>

Empiezas sellando correos a mano, encadenas los sellos en bloques, rompes la cadena por hacer tu ordenador demasiado rápido, eliges los diez minutos, y después minas la historia real: el fallo del desbordamiento de 2010, los primeros pools, la marcha de Satoshi, las FPGA y los ASIC, cuatro halvings, la bifurcación de 2013, la guerra del tamaño del bloque, Taproot, las inscripciones y las runas, y el final de 2026.

- **Gratis, sin anuncios, sin conexión, sin monedero.** No pide claves ni toca fondos reales. Todo corre en tu dispositivo.
- **Prueba de trabajo a escala de juego.** La minería automática comprueba hashes SHA-256d reales contra un objetivo fácil. El hashrate y la dificultad simulados marcan el ritmo de los intentos, manteniendo tiempos de bloque variables sin convertir tu dispositivo en un minero de Bitcoin. La dificultad se reajusta cada 2.016 bloques, las recompensas maduran a los 100 y hay halving cada 210.000. [Modelo y simplificaciones, en inglés](docs/MINING-MODEL.md).
- **Historia real.** Los hitos están en bloques reales con sus cifras reales; las citas enlazan al mensaje, correo o tuit original; cada capítulo lista sus fuentes.
- **21 capítulos, 45 vídeos cortos, una enciclopedia de 62 conceptos** con código real (de Bitcoin v0.1.5 a Bitcoin Core 30, BOLT 3, BIP) **y 15 entradas de código fuente comentado**, preguntas, logros y un laboratorio de ataque del 51 %.
- **Español e inglés completos.** Tanto la narración de los vídeos como los subtítulos y la interfaz siguen el idioma elegido.

En el laboratorio de ataques a BCH puedes ajustar el hashrate que desvías. Los sats especiales de tus bloques en solitario se guardan: tras madurar 100 bloques puedes conservarlos o vender cada categoría a mano.

## Cómo conseguirlo

| Plataforma | Cómo |
|---|---|
| Windows y Linux (`x86_64`, nativo sin navegador) | [Descargar `.zip` de Windows o `.tar.gz` de Linux](https://github.com/SpamToSats/spam-to-sats/releases/latest) · [Compilar escritorio](docs/BUILD.es.md#escritorio-nativo-linux-y-windows) |
| Android (arm64, Android 8 o superior) | [Descargar la APK firmada](https://github.com/SpamToSats/spam-to-sats/releases/latest) · [Compilarla](docs/BUILD-ANDROID.md) |
| Web / navegadores de Linux, Windows y macOS | [Jugar en el navegador](https://spamtosats.com) · [Compilar la web](docs/BUILD.es.md#web-y-ordenadores). Probado en Chrome. |
| Nostr (edición Génesis) | [Juega la edición Génesis descentralizada](https://npub10504el4egfeeyrjy9aym8tu4g8tzf0ycp3ztyjlae5u8e4krtyts9v2u9j.nsite.lol/): la versión 1.0.11 congelada como nsite, servida desde servidores Blossom mediante una nota firmada en Nostr, sin dominio ni empresa de hosting. No se actualiza con las nuevas versiones. |
| iOS | Adaptador web experimental sin donaciones; prepara sus recursos con `bash ios/build.sh`. Todavía sin proyecto Xcode ni compilación verificada: [guía en español](docs/BUILD.es.md#ios) |

**[Cómo compilar cada plataforma, en español](docs/BUILD.es.md):** requisitos, comandos, archivos generados y qué está probado. `desktop/` compila los ejecutables autónomos para Linux y Windows (`qa/desktop/` sigue disponible para pruebas JNI y capturas). La arquitectura y los créditos están en el [README en inglés](README.md).

Las versiones publicadas incluyen la campaña completa, la narración original y ambos idiomas de interfaz. Las versiones ultracomprimidas para inscripciones, las de solo inglés y las comparaciones de Opus son experimentos, no descargas publicadas. No se ha inscrito nada.

La interfaz comparte los mismos paneles en todas las plataformas: una columna en móvil y dos en pantallas anchas. **Ajustes → Orientación** permite elegir Automática, Vertical u Horizontal. Android y el adaptador de iOS solicitan el giro al sistema; en la web puede ser necesario girar el dispositivo manualmente.

## Licencia

El código del proyecto se publica bajo la [licencia MIT](LICENSE). Las pistas de narración en español e inglés se generaron con [Qwen3-TTS](https://github.com/QwenLM/Qwen3-TTS) bajo licencia Apache 2.0 (véase `android/assets/vo/LICENSE-QWEN3-TTS.txt`). El código, las fuentes y otros recursos de terceros conservan sus respectivas licencias y avisos.

## Donaciones

Spam to Sats es gratis y lo seguirá siendo. Si te ha enseñado algo y quieres dar las gracias, esta es la dirección Bitcoin de donaciones del autor:

```
bc1q5gtv4zkzrd9t3hk5nnfx6v773km4a3v56s8dhv
```

![QR de donaciones Bitcoin](docs/donation-qr.png)

La misma dirección y el QR están en el juego web, en **Más → Donar**. Las compilaciones de Android e iOS excluyen las donaciones (opción Rust `no_donations`), porque las tiendas de apps no las permiten; su menú **Más** enlaza a este repositorio y al juego web. El juego no guarda fondos ni envía pagos: la donación se realiza desde el monedero.

Es una simulación para aprender. Nada de lo que contiene es consejo financiero, y nada en él mina, guarda ni mueve bitcoin de verdad.
