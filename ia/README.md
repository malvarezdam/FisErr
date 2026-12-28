# Parte de IA: FisErr como herramienta para Claude, ChatGPT y Gemini

FisErr © 2026 Martín Álvarez de Araya. El uso es gratuito y siempre se debe citar al autor ([LICENSE](../LICENSE)).

Una IA puede usar FisErr para **propagar errores**. Obtiene los mismos números que la aplicación, redondeados según la GUM, y la fórmula del error en LaTeX. Todo pasa por **`fiserr-cli`**, que funciona de dos maneras:

- como línea de comandos con JSON;
- como servidor [MCP](https://modelcontextprotocol.io) (`fiserr-cli mcp`), el estándar con que las apps de IA se conectan a herramientas.

| IA | Dónde funciona | Cómo se conecta | Carpeta | Descarga |
|---|---|---|---|---|
| **Claude** | Claude Code (terminal o pestaña *Code*) | Plugin con la skill `fiserr` | [`claude/`](claude/) | `FisErr_Claude.zip` |
| | Claude Desktop (chat) | Servidor MCP | — | instalador |
| **ChatGPT** | Codex (terminal, VS Code o app de Codex), con tu cuenta de ChatGPT | Servidor MCP | [`chatgpt/`](chatgpt/LEEME.md) | `FisErr_ChatGPT-Codex.zip` |
| **Gemini** | Gemini CLI | Extensión con servidor MCP | [`gemini/`](gemini/LEEME.md) | `FisErr_Gemini.zip` |
| Otras (Cursor, VS Code…) | Cualquier app compatible con MCP | Servidor MCP | — | `fiserr-cli.exe` |

Las descargas están en la [última versión publicada](https://github.com/malvarezdam/FisErr/releases/latest).

> Los chats web de ChatGPT y de Gemini no pueden ejecutar programas en tu computador. Por eso se usan Codex y Gemini CLI, que sí pueden y vienen con las mismas cuentas.

## Instalador para las tres

En PowerShell:

```powershell
irm https://raw.githubusercontent.com/malvarezdam/FisErr/main/ia/instalar.ps1 | iex
```

[`instalar.ps1`](instalar.ps1) hace lo siguiente:

1. Descarga `fiserr-cli.exe` en `%USERPROFILE%\.fiserr\`.
2. Lo registra como servidor MCP en **Claude Desktop**, **Gemini CLI** y **Codex**, en las que encuentre instaladas. Antes guarda una copia `.bak` de cada configuración.
3. Muestra la configuración para otras apps.

## Claude Code: plugin

```text
/plugin marketplace add malvarezdam/FisErr
/plugin install fiserr@fiserr
```

La primera vez que Claude use la skill, descargará `fiserr-cli.exe`. Si prefieres no instalar el plugin, descomprime `FisErr_Claude.zip` en la raíz de un proyecto: queda `.claude\skills\fiserr\` con el `.exe` incluido.

## Contenido

| Archivo | Qué es |
|---|---|
| `fiserr-cli/` | Código de la herramienta: comandos JSON (`src/main.rs`), servidor MCP (`src/mcp.rs`) y sus pruebas. |
| `guia_ia.md` | Instrucciones para la IA: cuándo usar cada herramienta y cómo informar los resultados. Los paquetes la incluyen como `AGENTS.md` (Codex) y `GEMINI.md` (Gemini). |
| `claude/` | Plugin de Claude Code: `skills/fiserr/` con SKILL.md. |
| `chatgpt/` | `config.toml` de ejemplo para Codex e instrucciones. |
| `gemini/` | `gemini-extension.json` de la extensión e instrucciones. |
| `instalar.ps1` | Instalador para las tres IA. |
| `crear_paquetes.bat` | Compila la herramienta y arma los zips en `dist/`. |
