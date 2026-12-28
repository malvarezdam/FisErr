# FisErr: instrucciones para Claude

## Autor y derechos
- **Dueño y autor:** Martín Álvarez de Araya (GitHub `malvarezdam`), el usuario con quien trabajas. Todo el proyecto es obra suya.
- **Licencia** (`LICENSE`): propia, no de código abierto.
  - Uso gratuito para cualquier fin, citando siempre al autor.
  - Prohibido venderlo o cobrar por él, presentarlo como propio, copiar, modificar o redistribuir el código fuente, crear obras derivadas y usarlo para entrenar IA.
  - No la cambies ni la debilites sin que él lo pida.
- **Avisos de autoría:** mantenlos en todo lo que se publique. Están en `LICENSE`, en la cabecera de los `.rs` principales, en `authors` de Cargo, en `plugin.json` y `marketplace.json`, en la ventana «Acerca de» (`src/gui/about.rs`), en los LEEME de los zips, en `ia/guia_ia.md`, en SKILL.md y en las instrucciones del servidor MCP.
- **Cita:** «Álvarez de Araya, M. (2026). FisErr (v1.0). https://github.com/malvarezdam/FisErr».

## Estructura
FisErr es una calculadora de propagación de errores según la GUM. El paquete `fiserr` (aplicación y biblioteca) está en la raíz y `ia/fiserr-cli` es el otro miembro del workspace. La arquitectura y el historial están en `PLAN.md`.

| Ruta | Qué es |
|---|---|
| `src/` | Aplicación (`app.rs`, `examples.rs`, `gui/`) y biblioteca con **toda la lógica numérica**: `config.rs`, `model/`, `propagation.rs` y `rounding.rs`. |
| `tests/` | Pruebas de la aplicación y del idioma. |
| `ia/fiserr-cli/` | Comandos JSON `errores` y `plantilla` (`main.rs`) y servidor MCP (`mcp.rs`). |
| `ia/claude/`, `ia/chatgpt/`, `ia/gemini/` | Plugin con la skill `fiserr`, configuración de Codex y extensión de Gemini CLI. |
| `ia/guia_ia.md` | Instrucciones comunes, que los paquetes copian como `AGENTS.md` y `GEMINI.md`. |
| `manual/` | Fuente LaTeX del manual, sus PDF y `MANUAL.md`. |

**Relación con FisGraf:** eran un solo repositorio (`malvarezdam/FisGraf-FisErr`) y se separaron el 2026-12-28. Ninguno depende del otro, pero los dos tienen su copia de las ecuaciones (`src/model/`), la propagación, el redondeo GUM, la calculadora (`src/gui/calculator.rs`) e `i18n.rs`. Si corriges un error en una de esas piezas, avisa al usuario de que FisGraf necesita el mismo arreglo.

**Reglas de la parte de IA (`ia/`):**
- La skill `ia/claude/skills/fiserr/` es la única copia en git. Es a la vez el plugin (publicado por `.claude-plugin/marketplace.json`) y el contenido de `FisErr_Claude.zip`. Hay una copia instalada en `~/.claude/skills/fiserr/` (con el `.exe`): si cambias la skill, actualízala.
- Si la skill no encuentra el `.exe`, lo descarga de la URL fija de la Release v1.0.0 y comprueba su SHA-256, que está en SKILL.md. No cambies ni borres `fiserr-cli.exe` de esa Release. Si publicas otro `.exe`, actualiza antes la URL y la huella en SKILL.md: **cada compilación da una huella distinta**, así que el `.exe` publicado, el de los zips y la huella deben salir de la misma.
- La skill no debe tener rutas de este computador. Busca el `.exe` junto al SKILL.md, en `~/.fiserr/` o en el PATH.
- `instalar.ps1` y `crear_paquetes.ps1` deben quedar solo con caracteres ASCII.
- Si cambia la interfaz JSON de `fiserr-cli`, actualiza la skill, el esquema de las herramientas en `mcp.rs`, `ia/guia_ia.md` y `AGENTS.md`.

## Comandos
- **Compilar, probar y revisar:** `cargo build --workspace`, `cargo test --workspace` y `cargo clippy --workspace --all-targets`.
- **Abrir la app:** `cargo run`. **Herramienta:** `cargo build --release -p fiserr-cli`.
- **Ejecutable normal:** `crear_ejecutable.bat` deja `FisErr.exe` en la raíz (ignorado en git).
- **Manual:** `manual/compilar.bat` genera `manual/Manual_FisErr.pdf` y `manual/Manual_FisErr_EN.pdf`. `manual/manual_en.tex` es la traducción de `manual/manual.tex`: si cambias uno, cambia el otro.
- **Distribución:** todo va a `dist/`, con `+crt-static` en `target/portable`.
  - `crear_portable.bat` → `FisErr-portable.zip`.
  - `ia/crear_paquetes.bat` → `FisErr_Claude.zip`, `FisErr_ChatGPT-Codex.zip`, `FisErr_Gemini.zip` y `fiserr-cli.exe`.
  - `crear_distribucion.bat` hace todo (manuales incluidos). Después se publica con `gh release create vX.Y.Z dist/* …`.
- **Versión:** está en `[workspace.package]` de `Cargo.toml`, en `ia/claude/.claude-plugin/plugin.json`, en `.claude-plugin/marketplace.json` y en `ia/gemini/gemini-extension.json`.
- **Scripts `.bat`:** llaman a otros scripts con ruta completa (`call "%~dp0otro.bat"`). Claude Code define `NoDefaultCurrentDirectoryInExePath`, y entonces cmd no encuentra un script por su nombre solo. `.gitattributes` fuerza CRLF en `.bat` y `.ps1`.

## Reglas de trabajo
- **Al terminar un cambio:**
  - la compilación no debe dar errores;
  - `cargo test --workspace` debe quedar en verde;
  - clippy no debe dar advertencias nuevas.

  Después anótalo en `PLAN.md` y haz un commit.
- **Commits intermedios:** si la sesión puede cortarse a mitad de un cambio grande, haz commits intermedios con el prefijo `WIP:`.
- **Idioma:** comentarios de usuario en **español**; identificadores de código en inglés.
- **Textos de la interfaz y mensajes:** siempre en **español e inglés**, juntos en el código (`src/i18n.rs`): `t("Guardar", "Save")`, `tf!("{n} puntos" => "{n} points")` y `Tr("…", "…")` en tablas constantes. El español es el idioma por defecto. `fiserr-cli` responde siempre en español. En inglés los números llevan siempre punto: la coma se decide con `i18n::decimal_comma`, no con el campo del archivo directamente. Las pruebas en inglés van en `tests/idioma.rs`, porque el idioma es global al proceso.
- **Lógica numérica:** vive solo en `src/`. `fiserr-cli` la usa; no la copies.

## Entorno
- **Sistema:** Windows 11, Rust 1.97 y MiKTeX 25.12 (`lualatex`, solo para el manual).
- **Repositorio:** https://github.com/malvarezdam/FisErr (rama `main`). Las descargas van en sus Releases, no en git.
- **Google Drive:** si la carpeta está en una unidad sincronizada, no muevas carpetas y borres enseguida la ruta vieja: Drive puede aplicar el borrado a los archivos ya movidos. Haz antes un commit.
- **Barras invertidas en Rust:** al escribir código Rust con barras invertidas a través de un heredoc de bash, se pierden las dobles (`\\`). Usa la herramienta Write/Edit o cadenas crudas `r"…"`.
- **Perl con texto en español:** con `perl -pi`, usa `-CSD -Mutf8`. Sin `-Mutf8`, las tildes del propio script se corrompen.
- **Nombres de archivo en Windows:** no distinguen mayúsculas; por eso los PDF publicados se llaman `Manual_*.pdf` y no `MANUAL.pdf`.
