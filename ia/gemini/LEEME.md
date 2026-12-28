# FisErr para Gemini

FisErr © 2026 Martín Álvarez de Araya. Uso gratuito citando al autor ([LICENSE](../../LICENSE)).

Con esto, **Gemini CLI** (la terminal de Gemini, gratis con una cuenta de Google) puede usar FisErr como herramienta para propagar errores.

> **Nota:** la app web y el chat de Gemini (gemini.google.com) no pueden ejecutar programas en tu computador. Para eso está Gemini CLI.

## Instalación automática

En PowerShell:

```powershell
irm https://raw.githubusercontent.com/malvarezdam/FisErr/main/ia/instalar.ps1 | iex
```

Si ya usaste Gemini CLI al menos una vez (existe `%USERPROFILE%\.gemini`), el instalador registra el servidor `fiserr` en `%USERPROFILE%\.gemini\settings.json`. Antes guarda una copia `.bak`.

## Como extensión de Gemini CLI

1. Descarga **FisErr_Gemini.zip** de la [última versión](https://github.com/malvarezdam/FisErr/releases/latest) y descomprímelo.
2. Instala la carpeta `fiserr`:

   ```powershell
   gemini extensions install "C:\ruta\a\fiserr"
   ```

   Si tu versión de Gemini CLI no acepta rutas locales, usa `gemini extensions link "C:\ruta\a\fiserr"`, o el método manual de abajo.

La extensión trae el ejecutable, la configuración del servidor (`gemini-extension.json`) y las instrucciones para Gemini (`GEMINI.md`).

## Manual

Descarga **fiserr-cli.exe** y guárdalo, por ejemplo, como `C:\Users\TU_USUARIO\.fiserr\fiserr-cli.exe`. Después agrega esto a `%USERPROFILE%\.gemini\settings.json`:

```json
{
  "mcpServers": {
    "fiserr": {
      "command": "C:\\Users\\TU_USUARIO\\.fiserr\\fiserr-cli.exe",
      "args": ["mcp"],
      "timeout": 300000
    }
  }
}
```

Comprueba con `/mcp` dentro de Gemini CLI que aparece `fiserr` con sus 2 herramientas. Después pídele, por ejemplo: «calcula el error de g = 4π²L/T² con L = 1,000 ± 0,001 m y T = 2,007 ± 0,005 s».
