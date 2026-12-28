# FisErr para ChatGPT (Codex)

FisErr © 2026 Martín Álvarez de Araya. Uso gratuito citando al autor ([LICENSE](../../LICENSE)).

Con esto, **Codex**, el agente de programación de OpenAI, puede usar FisErr como herramienta para propagar errores. Codex viene incluido con ChatGPT Plus, Pro, Business y Edu, y se usa con la misma cuenta. Hay tres formas de usarlo: la terminal (`codex`), la extensión para VS Code o la app de Codex.

> **Nota:** el chat de ChatGPT (web o app) no puede ejecutar programas en tu computador. Solo se conecta a servidores MCP publicados en internet. Para usar FisErr desde tu cuenta de ChatGPT, usa Codex.

## Instalación automática

En PowerShell:

```powershell
irm https://raw.githubusercontent.com/malvarezdam/FisErr/main/ia/instalar.ps1 | iex
```

Si ya usaste Codex al menos una vez (existe `%USERPROFILE%\.codex`), el instalador agrega el servidor `fiserr` a `%USERPROFILE%\.codex\config.toml`. Antes guarda una copia `.bak`.

## Manual

1. Descarga **FisErr_ChatGPT-Codex.zip** de la [última versión](https://github.com/malvarezdam/FisErr/releases/latest) y descomprímelo. Trae `fiserr-cli.exe`, `config.toml` y `AGENTS.md`.
2. Guarda `fiserr-cli.exe` en una carpeta fija, por ejemplo `C:\Users\TU_USUARIO\.fiserr\`.
3. Copia el bloque de `config.toml` a `%USERPROFILE%\.codex\config.toml`, con tu ruta. Si tu versión de Codex tiene el comando `mcp`, en su lugar puedes ejecutar:

   ```powershell
   codex mcp add fiserr -- "C:\Users\TU_USUARIO\.fiserr\fiserr-cli.exe" mcp
   ```

4. **Opcional:** agrega el contenido de `AGENTS.md` a `%USERPROFILE%\.codex\AGENTS.md`. Así Codex sabe cuándo usar FisErr y cómo informar los resultados.

Dentro de Codex, `/mcp` muestra los servidores conectados. Después pídele, por ejemplo: «calcula el error de g = 4π²L/T² con L = 1,000 ± 0,001 m y T = 2,007 ± 0,005 s».
