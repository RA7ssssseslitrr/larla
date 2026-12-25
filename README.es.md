# Larla

[English](README.md) · **Español**

[![Comprobaciones](https://github.com/RA7ssssseslitrr/larla/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/RA7ssssseslitrr/larla/actions/workflows/ci.yml)
[![Licencia: MIT](https://img.shields.io/badge/licencia-MIT-blue.svg)](LICENSE)

Un programa de escritorio gratis para guardar en tu ordenador tus prompts, skills, asistentes, procesos y guías para la
IA, encontrarlos en un segundo y copiarlos desde cualquier otro programa. Si quieres, compartes una biblioteca con tu
equipo o un texto con todo el mundo.

Un *prompt* es lo que le escribes a una IA como ChatGPT o Claude. Una *skill* es un conjunto de instrucciones que algunos
programas de IA cargan cuando las necesitan.

> **Esta es la primera versión.** Sus pruebas pasan en Windows, macOS y Linux, pero la ha usado muy poca gente, y nadie
> en un Mac. No se actualiza sola. Si algo falla, [cuéntanoslo](https://github.com/RA7ssssseslitrr/larla/issues).

![La ventana principal: qué quieres hacer, y tus textos en fichas que enseñan cómo empiezan](docs/images/main.png)

- **Rellena y copia.** Un texto tiene huecos. Escribe en ellos, pulsa un botón y pégalo en tu IA.
- **Desde cualquier sitio.** Con el programa abierto, <kbd>Ctrl</kbd> + <kbd>Mayús</kbd> + <kbd>Espacio</kbd> abre una
  ventana pequeña encima de cualquier otro (<kbd>Cmd</kbd> en un Mac). En Ajustes puedes dejarlo listo al cerrar la
  ventana.
- **Cada cambio se guarda.** Mira cada versión, compárala y vuelve atrás.
- **Te avisa antes de usarlo.** Busca texto oculto, claves secretas y órdenes peligrosas. No lo encuentra todo: lee lo
  que le das a una IA.
- **Es tuyo.** Archivos de texto en una carpeta. Sin cuenta, sin internet y sin pagar.
- En español, inglés, portugués de Brasil y japonés. Trae una biblioteca para empezar, en español y en inglés, escrita
  con IA.

<img src="docs/images/quick.png" width="520" alt="La ventana pequeña, con lo que encuentra para «angry customer»">

## Instalar

Desde la [página de descargas](https://github.com/RA7ssssseslitrr/larla/releases/latest):

| Ordenador | Archivo |
| --- | --- |
| Windows 10 u 11 | termina en `-setup.exe` |
| Mac con chip de Apple (M1 o posterior) | termina en `_aarch64.dmg` |
| Mac con chip de Intel, y macOS 11 o posterior | termina en `_x64.dmg` |
| Linux de 2022 o posterior | termina en `.deb` (Debian, Ubuntu) o en `.rpm` (Fedora, openSUSE) |

**Acerca de este Mac**, en el menú Apple, dice qué chip tiene.

**Windows y macOS te van a avisar**, como con cualquier programa sin una firma de pago.

- **Windows**: «Windows protegió su PC». Pulsa **Más información** y **Ejecutar de todas formas**.
- **macOS**: cierra el mensaje, abre **Ajustes del Sistema → Privacidad y seguridad**, baja y pulsa **Abrir
  igualmente**. Está ahí más o menos una hora.

**En Linux con Wayland**, como en Ubuntu y Fedora, las teclas de la ventana pequeña no funcionan solas. En los ajustes
de tu sistema, crea un atajo de teclado con la orden `larla --quick`. En el programa está en **Ajustes → Atajos**,
con un botón para copiarla.

<details>
<summary><b>Comprobar el archivo que has descargado</b></summary>

**La suma.** Descarga también `SHA256SUMS` y compara:

```sh
Get-FileHash .\el-archivo.exe                    # Windows, en PowerShell
shasum -a 256 el-archivo.dmg                     # macOS
sha256sum --check --ignore-missing SHA256SUMS    # Linux
```

**Dónde se fabricó.** El [programa de GitHub](https://cli.github.com) dice si se fabricó aquí, con este código:

```sh
gh attestation verify el-archivo --repo RA7ssssseslitrr/larla
```

</details>

## Primeros pasos

1. Abre **Comunidad** y busca algo que necesites: «responder a un cliente enfadado».
2. Escribe en los huecos, pulsa **Copiar texto** y pégalo en tu IA.
3. **Hacer mi versión** deja una copia en **Mi biblioteca**, para cambiarla como quieras.
4. **Importar** trae tus propios prompts desde archivos, carpetas o una dirección de GitHub.

## Compartir con un equipo

1. Crea una biblioteca y pulsa **Compartir** (**Mi biblioteca** no se comparte nunca). Necesitas una cuenta gratis de
   [GitHub](https://github.com/signup), y también cada persona a la que invites.
2. Elige quién puede verla: solo quien tú invites, o cualquiera.
3. Invita a cada persona por su nombre de GitHub. Verá la invitación en su programa.

Desde ese momento, cada cambio les llega solo a las demás. Si dos personas cambian el mismo texto a la vez, el programa
enseña los dos y tú eliges.

> **Un límite de GitHub:** todas las personas que invites a una biblioteca de tu cuenta personal pueden cambiarla. Para
> que alguien solo pueda leer, créala en una [organización](https://docs.github.com/es/organizations), también gratis.

Para darle un texto a todo el mundo, ábrelo y elige **Proponer a una biblioteca**. Las personas que cuidan esa
biblioteca lo leen y contestan.

## Conectar tu IA

En **Programas de IA** eliges qué bibliotecas puede leer tu IA. Está hecho para Claude, Codex, Cursor, Gemini CLI, GitHub
Copilot, Visual Studio Code y otros que hablan MCP, la forma común de conectar programas con una IA. Todavía no se ha
probado con los programas de verdad. [Qué se ha comprobado y qué archivos cambian (en inglés)](docs/AI-PROGRAMS.md).

## Privacidad

- No tenemos servidor ni recibimos datos de cómo lo usas.
- Tus textos solo salen de tu ordenador cuando los compartes o los propones, y van a GitHub.
- Lo que lee una IA conectada llega a la empresa de esa IA.
- [Todas las conexiones (en inglés)](docs/PRIVACY.md), y un interruptor para cortarlas.

## Fabricarlo desde el código

Necesitas [Rust](https://rustup.rs) y, en Linux, los paquetes de [crates/app-desktop](crates/app-desktop/README.md).

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.22.3 --locked
cargo install tauri-cli --version 2.13.1 --locked
cd crates/app-desktop
cargo tauri build
```

Los instaladores quedan en `target/release/bundle`. En inglés: [cómo está hecho](docs/ARCHITECTURE.md) ·
[el formato de los archivos](docs/LIBRARY-FORMAT.md)

## Participar

Un buen texto, una traducción, un problema que hayas encontrado o una idea valen tanto como el código. En inglés:
[cómo hacerlo](CONTRIBUTING.md) y [cómo nos tratamos](CODE_OF_CONDUCT.md). Un problema de seguridad se avisa
[en privado](SECURITY.md).

## Licencia

El programa es [MIT](LICENSE). Los textos de la biblioteca de la comunidad son [CC BY 4.0](LICENSE-CONTENT),
salvo que un texto diga otra.
