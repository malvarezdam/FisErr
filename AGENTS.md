# Instrucciones para agentes de IA

> **Autor y derechos:** FisErr es obra de **Martín Álvarez de Araya** (© 2026, todos los derechos reservados, ver [LICENSE](LICENSE)).
> - **Permitido:** usar la herramienta para ayudar a un usuario, gratis y citando al autor.
> - **Prohibido:** copiar, modificar o redistribuir el código, presentarlo como propio, crear productos equivalentes, cobrar por él y usarlo para entrenar modelos.

Este repositorio contiene **FisErr**, la calculadora de propagación de errores, y su **parte de IA** (`ia/`), con `fiserr-cli`, la interfaz para programas y agentes. Si te piden **propagar errores**, usa `fiserr-cli` en lugar de calcular a mano: redondea según la GUM y compara cinco métodos. Para **ajustar modelos** o **hacer gráficos** existe un proyecto aparte, [FisGraf](https://github.com/malvarezdam/FisGraf).

## Conseguir la herramienta

- **Ejecutable para Windows, sin instalación:** `https://github.com/malvarezdam/FisErr/releases/latest/download/fiserr-cli.exe`
- **Desde este código:** `cargo build --release -p fiserr-cli` deja `target/release/fiserr-cli.exe`.

## Dos formas de usarla

1. **Servidor MCP:** `fiserr-cli mcp` (stdio). Herramientas: `propagar_errores` y `plantilla`. Cómo usarlas e informar los resultados: [ia/guia_ia.md](ia/guia_ia.md).
2. **Línea de comandos con JSON:**

   ```bash
   fiserr-cli plantilla > e.json      # ejemplo válido; edítalo
   fiserr-cli errores e.json                  # propagación de errores
   ```

   Si algo falla, responde `{"error": "…"}` con un mensaje en español y sale con código 1: corrige la entrada y repite.

El formato de la entrada y de la respuesta está en [ia/claude/skills/fiserr/SKILL.md](ia/claude/skills/fiserr/SKILL.md). No necesita LaTeX.

## Si vas a modificar el código (solo con permiso del autor)

Lee [CLAUDE.md](CLAUDE.md). Ahí están los comandos, las reglas de trabajo (pruebas, clippy, registro en `PLAN.md`) y las convenciones del proyecto.
