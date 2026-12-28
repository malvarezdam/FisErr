<p align="center"><img src="assets/logo.png" width="140" alt="Logo de FisErr"></p>

<h1 align="center">FisErr</h1>

<p align="center"><b>Propagación de errores según la GUM: de la ecuación al resultado con su incertidumbre</b></p>

<p align="center">
  <a href="https://github.com/malvarezdam/FisErr/releases/latest"><img src="https://img.shields.io/github/v/release/malvarezdam/FisErr?label=versi%C3%B3n&color=14505A" alt="Última versión"></a>
  <a href="#descargas"><img src="https://img.shields.io/badge/Windows-10%20y%2011-14505A" alt="Windows: 10 y 11"></a>
  <a href="#compilar-desde-el-código"><img src="https://img.shields.io/badge/hecho%20en-Rust-14505A?logo=rust" alt="hecho en: Rust"></a>
  <a href="#cómo-se-usa"><img src="https://img.shields.io/badge/m%C3%A9todos-5-14505A" alt="métodos: 5"></a>
  <a href="#descargas"><img src="https://img.shields.io/badge/idioma-espa%C3%B1ol%20%7C%20English-14505A" alt="idioma: español | English"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/uso-gratuito%2C%20citando%20al%20autor-FFA412" alt="uso: gratuito, citando al autor"></a>
</p>

<p align="center">
  <a href="https://github.com/malvarezdam/FisErr/releases/latest/download/FisErr-portable.zip"><b>⬇ Descargar FisErr</b></a> ·
  <a href="manual/Manual_FisErr.pdf">Manual</a> ·
  <a href="manual/Manual_FisErr_EN.pdf">Manual in English</a> ·
  <a href="#usarlo-con-una-ia">Usarlo con una IA</a> ·
  <a href="#cómo-citar">Cómo citar</a>
</p>

**© 2026 Martín Álvarez de Araya.** Todos los derechos reservados. El uso es **gratuito** y siempre se debe **citar al autor**. Está prohibido venderlo, presentarlo como propio, copiar o modificar su código y usarlo para entrenar IA. Ver [LICENSE](LICENSE).

---

Calcula el **error de una magnitud** a partir de mediciones. Escribes la ecuación, indicas qué nombres son mediciones con error y cuáles son constantes, y obtienes el **valor final con su error** y la **función del error** en forma simbólica, según la GUM. La lógica numérica está escrita en Rust.

**Ejemplo:** la gravedad con un péndulo, con L = 1,000 ± 0,001 m y T = 2,007 ± 0,005 s.

| Escribes | FisErr entrega |
|---|---|
| `4*pi^2*L/T^2` | **g = 9,80 ± 0,05 m/s²** |

La función del error, en forma simbólica:

$$\sigma_g = \sqrt{\left(\frac{4\pi^2}{T^2}\right)^2 \sigma_L^2 + \left(\frac{8\pi^2 L}{T^3}\right)^2 \sigma_T^2}$$

Incluye una herramienta para que **Claude**, **ChatGPT** (Codex) y **Gemini** (Gemini CLI) propaguen errores con los mismos cálculos. Para ajustar modelos y hacer gráficos existe **[FisGraf](https://github.com/malvarezdam/FisGraf)**, un programa aparte.

**Contenido:** [¿FisGraf o FisErr?](#fisgraf-o-fiserr) · [Descargas](#descargas) · [Cómo se usa](#cómo-se-usa) · [Cómo escribir ecuaciones](#cómo-escribir-ecuaciones) · [Usarlo con una IA](#usarlo-con-una-ia) · [Cómo pedirle las cosas a la IA](#cómo-pedirle-las-cosas-a-la-ia) · [Problemas frecuentes](#problemas-frecuentes) · [Cómo citar](#cómo-citar) · [Compilar](#compilar-desde-el-código)

> **English:** FisErr is an error propagation calculator: type an equation and your measurements, and get the final value with its uncertainty and the symbolic error formula. Open the **Idioma / Language** menu and choose **English**. Free to use, always citing the author ([LICENSE](LICENSE)). In English, numbers use a decimal point. Manual: [FisErr manual (PDF)](manual/Manual_FisErr_EN.pdf).

## ¿FisGraf o FisErr?

| | **[FisGraf](https://github.com/malvarezdam/FisGraf)** | **FisErr** (este) |
|---|---|---|
| **Para qué** | Analizar una tabla de datos y hacer el gráfico | Obtener el error de una magnitud calculada con una fórmula |
| **Partes de** | Un Excel o CSV con mediciones | Una ecuación y el valor ± σ de cada medición |
| Barras de error y ajuste de modelos (parámetros ± σ, R², χ²) | Sí | No |
| Gráficos en LaTeX, PDF, PNG y SVG | Sí | No |
| Propagación de errores (cinco métodos, función del error) | Sí, en la pestaña **Propagación** | Sí, es todo el programa |
| Necesita MiKTeX o TeX Live | Solo para la vista LaTeX y para exportar | No |
| Skill para IA | `fisgraf`: ajustes y gráficos | `fiserr`: propagación de errores |

FisGraf ya incluye la calculadora de errores: con él no necesitas FisErr. FisErr es la opción ligera para quien solo quiere propagar errores, sin gráficos. La excepción es la IA: la propagación solo está en la skill `fiserr`.

## Descargas

Todo está en la **[última versión (Releases)](https://github.com/malvarezdam/FisErr/releases/latest)**. Es un programa para Windows 10 u 11 que no necesita instalación: descomprimes y haces doble clic.

| Archivo | Qué es |
|---|---|
| **[FisErr-portable.zip](https://github.com/malvarezdam/FisErr/releases/latest/download/FisErr-portable.zip)** | FisErr con su manual. |
| **[FisErr_Claude.zip](https://github.com/malvarezdam/FisErr/releases/latest/download/FisErr_Claude.zip)** | Skill `fiserr` para Claude Code con la herramienta incluida. |
| **[FisErr_ChatGPT-Codex.zip](https://github.com/malvarezdam/FisErr/releases/latest/download/FisErr_ChatGPT-Codex.zip)** | Herramienta y configuración para Codex (ChatGPT). |
| **[FisErr_Gemini.zip](https://github.com/malvarezdam/FisErr/releases/latest/download/FisErr_Gemini.zip)** | Extensión para Gemini CLI con la herramienta incluida. |
| **[fiserr-cli.exe](https://github.com/malvarezdam/FisErr/releases/latest/download/fiserr-cli.exe)** | La herramienta sola (línea de comandos y servidor MCP), para cualquier otra app. |

- No necesita LaTeX ni ningún otro programa.
- Si Windows muestra «Windows protegió su PC», pulsa *Más información → Ejecutar de todas formas* (los `.exe` no están firmados).

**Idioma:** la interfaz está en **español e inglés**. Se elige en el menú **Idioma / Language**, cambia al instante y se recuerda para la próxima vez. En inglés, los números llevan siempre punto decimal; en español, coma o punto, a elección.

**Manual:** este README es un resumen; cada opción está explicada en [Manual_FisErr.pdf](manual/Manual_FisErr.pdf) ([inglés](manual/Manual_FisErr_EN.pdf)). Para leer en GitHub: [MANUAL.md](manual/MANUAL.md).

## Cómo se usa

Escribes la ecuación, indicas qué nombres son mediciones con error y cuáles son constantes, y obtienes el resultado. No necesita LaTeX.

1. **Magnitud:** nombre (`g`), símbolo LaTeX opcional y unidad (`m/s^2`).
2. **Ecuación:** por ejemplo, `4*pi^2*L/T^2`. Pulsa **Detectar variables**.
3. **Tabla:** para cada nombre, elige *Variable medida* o *Constante* y escribe su valor y σ. La distribución (normal, uniforme o triangular) solo la usa Monte Carlo.
   σ es la incertidumbre estándar. Si solo conoces la resolución r del instrumento, usa σ = r/(2√3) con distribución **uniforme**.
4. **Correlaciones** (opcional): solo si dos mediciones no son independientes, por ejemplo si comparten instrumento.
5. **Método y nivel de confianza** (95 % por defecto).

**Ejemplo:** con L = 1,000 ± 0,001 m y T = 2,007 ± 0,005 s, el resultado es **g = 9,80 ± 0,05 m/s²**, con un error relativo de 0,51 %. T aporta cerca del 96 % de la varianza: para mejorar la medición, conviene medir mejor el periodo.

| FisErr entrega | Para qué sirve |
|---|---|
| **Resultado** redondeado según la GUM | Valor listo para el informe, con error relativo e incertidumbre expandida. |
| **Función del error** σ_f | La fórmula simbólica, no solo el número. |
| **Comparación de métodos** | Si los métodos difieren mucho, f no es lineal en el rango de tus errores: confía en Monte Carlo. |
| **Presupuesto de incertidumbre** | Cuánto aporta cada medición al error final. |
| **Histograma de Monte Carlo** | La distribución simulada, con su intervalo. |
| **Derivadas parciales** | ∂f/∂xᵢ de cada variable. |
| **Botones para copiar** | Resultado en LaTeX, entorno `align*` con la propagación, σ_f sola o texto simple. |

| Método de propagación | Úsalo cuando… |
|---|---|
| **Lineal** (derivadas parciales) | Casi siempre: σ_f = √(Σ (∂f/∂xᵢ)² σᵢ²). |
| Segundo orden | f es muy curva o los errores relativos son grandes. |
| Monte Carlo | Quieres el resultado más fiable sin suponer linealidad. |
| Kragten | Quieres el equivalente numérico del lineal (EURACHEM). |
| Cota máxima | Te piden el «error máximo»; es una cota, no una σ. |

Los cálculos se guardan en un `.fiserr.json`, que puede contener varios. El menú **Ejemplos** trae péndulo, densidad de un cilindro, resistencias en paralelo, energía cinética, ley de Snell y constante de un resorte.

**Redondeo (GUM):** la incertidumbre se da con 1 o 2 cifras significativas (regla del PDG) y el valor se redondea a la misma posición decimal: `9,793 ± 0,021`, `239 ± 4`.

## Cómo escribir ecuaciones

La sintaxis es la misma en la aplicación y en la IA. Los nombres se convierten solos a LaTeX en las fórmulas que copias.

| Elemento | Cómo se escribe |
|---|---|
| Operaciones | `+ - * / ^` (también `**`). La multiplicación puede ir implícita: `2pi`, `2(x+1)`. |
| Funciones | `sin cos tan asin acos atan sinh cosh tanh exp ln log10 sqrt abs` |
| Constantes | `pi`, `e` |
| Logaritmo | ⚠️ **`log` es el logaritmo natural**, igual que `ln`. Para base 10, usa `log10`. |
| Ángulos | ⚠️ **En radianes.** Para grados: `sin(t*pi/180)`. |
| Potencias | `-x^2` es −(x²); `2^3^2` es 2⁹. |
| Nombres | `omega` → ω, `T0` → T₀, `T_teo` → T_teo (se convierten solos a LaTeX). |

## Usarlo con una IA

La IA llama a `fiserr-cli` en vez de calcular por su cuenta, así que obtiene los mismos números que la aplicación. Todo se ejecuta en tu computador. Detalles en [ia/README.md](ia/README.md).

**Instalador para Claude Desktop, Codex y Gemini CLI**, en PowerShell:

```powershell
irm https://raw.githubusercontent.com/malvarezdam/FisErr/main/ia/instalar.ps1 | iex
```

Registra la herramienta en las apps que encuentre, guarda antes una copia `.bak` de cada configuración, y luego debes reiniciar la app.

**Plugin para Claude Code**, escribiendo en Claude Code:

```text
/plugin marketplace add malvarezdam/FisErr
/plugin install fiserr@fiserr
```

| Dónde | Cómo |
|---|---|
| **Un solo proyecto de Claude Code** | Descomprime `FisErr_Claude.zip` en la raíz del proyecto. |
| **ChatGPT** | Con **Codex**: ver [ia/chatgpt](ia/chatgpt/LEEME.md). |
| **Gemini** | Con **Gemini CLI**: ver [ia/gemini](ia/gemini/LEEME.md). |
| **Antigravity, Cursor, VS Code y otras** | Servidor MCP: `fiserr-cli.exe` con el argumento `mcp`. También puedes pedirle al agente que lea y siga [`SKILL.md`](ia/claude/skills/fiserr/SKILL.md). |

> Se necesita un agente que pueda ejecutar programas en tu computador con Windows. Los chats web (claude.ai, ChatGPT, Gemini) no pueden, aunque tengas una suscripción de pago. Por eso se usan Claude Code, Codex y Gemini CLI.

| La IA puede | Herramienta MCP | Comando |
|---|---|---|
| Propagar errores | `propagar_errores` | `fiserr-cli errores entrada.json` |
| Ver un JSON de ejemplo | `plantilla` | `fiserr-cli plantilla` |

Para que la IA haga ajustes y gráficos, usa [FisGraf](https://github.com/malvarezdam/FisGraf), que tiene su propia skill.

## Cómo pedirle las cosas a la IA

La skill ya le explica a la IA cómo usar la herramienta, así que no necesitas escribir JSON ni comandos. Lo que la IA no puede adivinar son **los datos y las decisiones físicas de tu experimento**, y de eso depende que el resultado sea correcto.

Normalmente la IA reconoce sola estas tareas. Si no lo hace, agrega **«usa FisErr»** al pedido.

### Lo que conviene incluir siempre

| Detalle | Cómo decirlo | Si lo omites |
|---|---|---|
| **Qué significa cada ±** | «σ estándar», «resolución de 1 mm» o «U expandida con k = 2». | La herramienta trabaja con la incertidumbre **estándar**. Si un ± es otra cosa y no lo aclaras, el error final queda mal. |
| **Mediciones y constantes** | «L y T son medidas; g₀ = 9,81 es exacta». | Una constante tratada como medición, o al revés, cambia el error final. |
| **Unidades** | Las de cada magnitud y las que quieres en el resultado. | Pueden mezclarse, por ejemplo cm con m. |
| **Ecuación exacta** | La fórmula, sin ambigüedad: «ln es natural, θ en grados». | Recuerda que `log` es natural y que los ángulos van en radianes. |
| **Correlaciones** | «L₁ y L₂ se midieron con la misma regla, ρ = 0,8». | Se suponen independientes. |
| **Decimales** | «Con punto decimal», si lo prefieres. | Se usa coma decimal. |

### Ejemplo de prompt

```text
Usa FisErr para calcular la densidad ρ = m/(pi*(d/2)^2*h).
- m = 45,32 ± 0,02 g (σ estándar de la balanza)
- d = 2,00 cm, con un pie de metro de resolución 0,005 cm
- h = 5,10 cm, con el mismo instrumento
Son mediciones independientes. Entrega ρ en g/cm^3, dime qué medición domina
el error y compara los cinco métodos. Dame también la fórmula en LaTeX.
```

### Antes de usar la respuesta

- Comprueba que los valores y σ que usó la IA sean los tuyos.
- Compara los métodos: si el lineal y Monte Carlo difieren mucho, confía en Monte Carlo.
- Si el resultado va en un informe, [cita la herramienta](#cómo-citar).

## Problemas frecuentes

| Problema | Solución |
|---|---|
| «Nombres en la ecuación: …» | Cambiaste la ecuación: pulsa **Detectar variables**. |
| Error al leer la ecuación | La multiplicación se escribe con `*` entre nombres (`L*T`, no `LT`), y los paréntesis deben cerrar. |
| Aparece un error al calcular | La ecuación no está definida en esos valores (raíz o logaritmo de un negativo, división por cero). |
| Los métodos dan valores muy distintos | f no es lineal en el rango de tus errores: usa Monte Carlo. |
| La cuenta con ángulos sale mal | Los ángulos van en radianes: `sin(t*pi/180)`. |

## Cómo citar

Si usas FisErr en un informe, artículo, tesis o presentación, cítalo así:

> Álvarez de Araya, M. (2026). *FisErr* (v1.0) [Software]. https://github.com/malvarezdam/FisErr

La app tiene el botón **Ayuda → Acerca de → Copiar cita**.

## Compilar desde el código

Requisito: [Rust](https://rustup.rs) 1.85 o más nuevo. LaTeX solo hace falta para rehacer el manual.

```bash
cargo run --release
```

```bash
cargo build --release -p fiserr-cli
```

```bash
cargo test --workspace
```

| Script (doble clic) | Qué hace |
|---|---|
| `crear_ejecutable.bat` | `FisErr.exe` en esta carpeta. |
| `crear_portable.bat` | `dist\FisErr-portable.zip`. |
| `ia\crear_paquetes.bat` | Los zips de IA y `fiserr-cli.exe` en `dist\`. |
| `manual\compilar.bat` | El manual en PDF, en español e inglés. |
| `crear_distribucion.bat` | Todo lo anterior: los archivos de una Release. |

| Carpeta | Contenido |
|---|---|
| `src/` | La aplicación (`app.rs`, `examples.rs`, `gui/`) y la biblioteca con la lógica: `model/` (ecuaciones), `propagation.rs` y `rounding.rs`. |
| `tests/` | Pruebas de la aplicación y del idioma. |
| `ia/` | `fiserr-cli` (comandos JSON y servidor MCP), la skill de Claude y las integraciones para ChatGPT y Gemini. |
| `manual/` | Fuente LaTeX del manual, sus PDF y el manual en Markdown. |
| `PLAN.md` | Arquitectura, decisiones e historial. |
