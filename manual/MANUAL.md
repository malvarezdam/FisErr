# Manual de uso de FisErr

**FisErr © 2026 Martín Álvarez de Araya.** Uso gratuito citando siempre al autor (sección 7).

Este manual explica cómo usar FisErr, la calculadora de propagación de errores, y `fiserr-cli`, la misma lógica por línea de comandos y como servidor MCP para que la use una IA.

<img src="../assets/logo.png" width="60" alt="Logo de FisErr">

**Contenido**

1. [Antes de empezar](#1-antes-de-empezar)
2. [FisErr](#2-fiserr)
3. [fiserr-cli](#3-fiserr-cli)
4. [Usarlo con una IA](#4-usarlo-con-una-ia)
5. [Referencia rápida](#5-referencia-rápida)
6. [Problemas frecuentes](#6-problemas-frecuentes)
7. [Autor, licencia y cómo citar](#7-autor-licencia-y-cómo-citar)

---

## 1. Antes de empezar

### Abrir el programa

Doble clic en `FisErr.exe`. No necesita instalación ni ningún otro programa: el `.exe` se puede copiar a cualquier carpeta, pendrive o computador con Windows 10 u 11. Se descarga en `FisErr-portable.zip`, o se compila con `crear_ejecutable.bat`.

### Convenciones de este manual

- **σ** es la *incertidumbre estándar* (el «error» de una medición, una desviación estándar).
- Las ecuaciones se escriben en **sintaxis calculable**: `4*pi^2*L/T^2`. Ver [§5.1](#51-cómo-escribir-ecuaciones).

---

## 2. FisErr

FisErr calcula el **error de una magnitud** a partir de mediciones: escribes la ecuación teórica, indicas cuáles son las variables medidas (con su error) y cuáles las constantes, y obtienes el **valor final con su error** y la **función del error**.

### 2.1 La ventana

- **Izquierda:** la lista de cálculos (*+ Nuevo*, *Duplicar*, *Eliminar*).
- **Derecha:** la calculadora: datos arriba y resultado abajo.
- **Abajo:** mensajes (archivo guardado, errores).

### 2.2 Paso a paso

1. **Magnitud:** el nombre del resultado (`g`), su símbolo LaTeX (opcional) y su unidad (`m/s^2`).
2. **Ecuación:** p. ej. `4*pi^2*L/T^2`. Pulsa **Detectar variables**.
3. En la tabla, para cada nombre:

   | Columna | Qué poner |
   |---|---|
   | Tipo | **Variable medida** (tiene error) o **Constante** (exacta). |
   | Valor | El valor medido o la constante. |
   | σ | Incertidumbre estándar (solo variables medidas). |
   | Distribución | **Normal** (por defecto), **Uniforme** (resolución de un instrumento) o **Triangular**. Solo la usa Monte Carlo. |
   | Símbolo LaTeX · Unidad | Opcionales; para la fórmula en LaTeX. |

   > Con la resolución r de un instrumento (p. ej. una regla de 1 mm): σ = r/(2√3) ≈ 0,29 mm, distribución uniforme.

4. **Correlaciones** (opcional): solo si dos mediciones no son independientes (p. ej. comparten el instrumento). Elige las dos variables y su ρ, entre −1 y 1.
5. **Método**: lineal (el estándar), segundo orden, Monte Carlo, Kragten o cota máxima. Ver [§5.2](#52-qué-método-elegir).
6. **Nivel de confianza** para la incertidumbre expandida (95 % por defecto).
   - **Opciones de Monte Carlo:** número de muestras (200 000 por defecto) y semilla fija.

### 2.3 El resultado

| Sección | Qué muestra |
|---|---|
| **Resultado** (en verde) | `g = 9,80 ± 0,05 m/s²`, redondeado según la GUM. |
| Error relativo · incertidumbre expandida | `0,50 %` · `U = 0,096 m/s² (95 %, k = 1,96)`. En Monte Carlo: el intervalo de cobertura. |
| **Función final con su error** | f(x) y **σ_f(x)** en forma simbólica, p. ej. `σ_g = √((4π²/T²)²·σ_L² + (−8π²L/T³)²·σ_T²)`. |
| **Comparación de métodos** | Valor, σ e intervalo según los 5 métodos. Si difieren mucho, f no es lineal en el rango de tus errores: confía en Monte Carlo. |
| **Presupuesto de incertidumbre** | Cuánto aporta cada medición al error final. Para mejorar el resultado, mejora primero la medición con mayor %. |
| **Distribución de Monte Carlo** | Histograma de los valores simulados, con el intervalo y la media. |
| **Derivadas parciales** | ∂f/∂xᵢ de cada variable. |

**Botones para copiar:**

| Botón | Qué copia |
|---|---|
| Copiar resultado LaTeX | `$g = \left(9{,}80 \pm 0{,}05\right)\,\unit{m/s^2}$` |
| Copiar fórmula de propagación | Un entorno `align*` con f, σ_f y cada derivada, listo para el informe. |
| Copiar σ_f en LaTeX | Solo la función del error. |
| Copiar texto | `g = 9,80 ± 0,05 m/s^2` |

### 2.4 Menús y archivos

| Menú | Opción |
|---|---|
| Archivo | Nuevo (Ctrl+N), Abrir… (Ctrl+O), Guardar (Ctrl+S), Salir |
| Ejemplos | Péndulo, densidad de un cilindro, resistencias en paralelo, energía cinética, ley de Snell y constante de un resorte |
| Ver | Coma decimal (`9,80`) o punto (`9.80`). En inglés no aparece: siempre punto |
| Idioma / Language | Español o English. Se recuerda para la próxima vez |
| Ayuda | Acerca de FisErr… |

Los cálculos se guardan como `.fiserr.json`, que puede contener varios. Si hay cambios sin guardar, el título muestra **●**.

---

## 3. fiserr-cli

Programa de línea de comandos con los mismos cálculos, pensado para scripts y para que una IA lo use como herramienta. Recibe y devuelve **JSON**.

**Dónde conseguirlo:** `fiserr-cli.exe` está en la página de descargas del repositorio. También puedes compilarlo con `cargo build --release -p fiserr-cli` (queda en `target\release\`). Con `fiserr-cli mcp` funciona como servidor MCP (sección 4).

| Comando | Qué hace |
|---|---|
| `fiserr-cli errores entrada.json` | Propagación de errores. |
| `fiserr-cli plantilla` | Imprime un JSON de ejemplo listo para editar. |
| `fiserr-cli ayuda` | Ayuda resumida. |

En lugar de un archivo se puede pasar `-` para leer el JSON de la entrada estándar. Si algo falla, la respuesta es `{"error": "…"}` con un mensaje en español.

### 3.1 `errores`

```json
{
  "nombre": "g", "unidad": "m/s^2",
  "ecuacion": "4*pi^2*L/T^2",
  "variables": { "L": { "valor": 1.0, "sigma": 0.0003, "distribucion": "uniforme" }, "T": [2.007, 0.005] },
  "constantes": {},
  "metodo": "lineal"
}
```

| Campo | Valores |
|---|---|
| `variables` | `[valor, sigma]` o `{valor, sigma, distribucion, unidad, latex}` |
| `constantes` | `{"nombre": valor}` |
| `correlaciones` | `[{"a": "x", "b": "y", "rho": 0.3}]` |
| `metodo` | `lineal`, `segundo_orden`, `monte_carlo`, `kragten`, `cota_maxima` |
| `nivel`, `muestras`, `coma_decimal` | Nivel de confianza, muestras de Monte Carlo, coma o punto |

**Respuesta:**
- `resultado` (`"g = 9,80 ± 0,05 m/s^2"`), `resultado_latex`, `valor`, `sigma`, `error_relativo_pct`, `intervalo`;
- `funcion_error` y `funcion_error_latex` (σ_f simbólica), `formula_latex`, `derivadas`;
- `metodos` (los 5), `presupuesto` y `avisos`.

---

## 4. Usarlo con una IA

Una IA puede usar `fiserr-cli` como herramienta: obtiene los mismos números que la aplicación, redondeados según la GUM. Basta con pedir lo que necesitas, por ejemplo:

- «Calcula el error de g = 4π²L/T² con L = 1,000 ± 0,001 m y T = 2,007 ± 0,005 s».
- «¿Qué medición domina el error de la densidad?».

La IA informará el resultado y qué medición domina el error, y puede darte la fórmula de propagación en LaTeX.

| Dónde | Cómo se instala |
|---|---|
| **Todas: Claude Desktop, Codex y Gemini CLI** | En PowerShell: `irm https://raw.githubusercontent.com/malvarezdam/FisErr/main/ia/instalar.ps1 \| iex`. El instalador:<br>• descarga la herramienta en `%USERPROFILE%\.fiserr\`;<br>• la registra en las apps que encuentre instaladas;<br>• guarda antes una copia `.bak` de cada configuración.<br>Reinicia la app después. |
| **Claude Code** (terminal o pestaña *Code*) | Plugin: `/plugin marketplace add malvarezdam/FisErr` y después `/plugin install fiserr@fiserr`. La primera vez descarga `fiserr-cli.exe` en `%USERPROFILE%\.fiserr\`. |
| **Un solo proyecto de Claude Code** | Descomprime `FisErr_Claude.zip` (de la página de descargas) en la raíz del proyecto: queda `.claude\skills\fiserr\` con el `.exe` incluido. |
| **ChatGPT** | Con **Codex**, el agente de OpenAI incluido en ChatGPT Plus, Pro, Business y Edu. Usa el instalador, o `FisErr_ChatGPT-Codex.zip`: trae `config.toml` para `%USERPROFILE%\.codex\` y `AGENTS.md` con las instrucciones. El chat web de ChatGPT no puede ejecutar programas en tu computador. |
| **Gemini** | Con **Gemini CLI**. Usa el instalador, o descomprime `FisErr_Gemini.zip` y ejecuta `gemini extensions install <carpeta fiserr>`. El chat web de Gemini no puede ejecutar programas en tu computador. |
| **Cursor, VS Code y otras** | Servidor MCP: `fiserr-cli.exe` con el argumento `mcp`. |

Al usar la herramienta, la IA menciona que los resultados se hicieron con FisErr, de Martín Álvarez de Araya. Cítalo también en tus informes (sección 7).

Para desactivarlo: `/plugin uninstall fiserr`, borra la carpeta `.claude\skills\fiserr\` del proyecto, o quita la entrada `fiserr` de la configuración MCP.

---

## 5. Referencia rápida

### 5.1 Cómo escribir ecuaciones

| Elemento | Cómo se escribe |
|---|---|
| Operaciones | `+ - * / ^` (también `**`). La multiplicación puede ir implícita: `2pi`, `2(x+1)` |
| Funciones | `sin cos tan asin acos atan sinh cosh tanh exp ln log10 sqrt abs` |
| Constantes | `pi`, `e` |
| Logaritmo | **`log` = logaritmo natural** (igual que `ln`); base 10: `log10` |
| Ángulos | En radianes; para grados: `sin(t*pi/180)` |
| Potencias | `-x^2` es −(x²); `2^3^2` = 2⁹ |
| Nombres | `omega` → ω, `T0` → T₀, `T_teo` → T_teo (se convierten solos a LaTeX) |

### 5.2 Qué método elegir

| Método | Úsalo cuando… |
|---|---|
| Lineal (derivadas parciales) | Casi siempre: σ_f = √(Σ (∂f/∂xᵢ)² σᵢ²). |
| Segundo orden | f es muy curva o los errores relativos son grandes. |
| Monte Carlo | Quieres el resultado más fiable sin suponer linealidad. |
| Kragten | Quieres el equivalente numérico del lineal (EURACHEM). |
| Cota máxima | Te piden el «error máximo»; es una cota, no una σ. |

**Redondeo (GUM):** la incertidumbre se da con 1 o 2 cifras significativas (regla del PDG) y el valor se redondea a la misma posición decimal: `9,793 ± 0,021`, `239 ± 4`.

---

## 6. Problemas frecuentes

| Problema | Solución |
|---|---|
| «Nombres en la ecuación: …» | Cambiaste la ecuación: pulsa **Detectar variables**. |
| Error al leer la ecuación | Entre nombres, la multiplicación se escribe con `*` (`L*T`, no `LT`), y los paréntesis deben cerrar. |
| Aparece un error al calcular | La ecuación no está definida en esos valores (raíz o logaritmo de un negativo, división por cero). |
| Los métodos dan valores muy distintos | f no es lineal en el rango de tus errores: usa Monte Carlo. |
| «Windows protegió su PC» | El `.exe` no está firmado: pulsa *Más información → Ejecutar de todas formas*. |

---

## 7. Autor, licencia y cómo citar

FisErr y fiserr-cli son obra de **Martín Álvarez de Araya** (© 2026, todos los derechos reservados).

- **Uso gratuito** para cualquier fin (personal, académico, docente, de investigación o profesional): nadie debe pagar por usarlo.
- **Cita obligatoria:** todo uso, y todo informe, artículo, tesis o presentación con resultados hechos con él, debe citar al autor:

  > Álvarez de Araya, M. (2026). *FisErr* (v1.0) [Software]. https://github.com/malvarezdam/FisErr

  En la aplicación: **Ayuda → Acerca de → Copiar cita**.
- **Prohibido** sin permiso escrito del autor:
  - venderlo o cobrar por él;
  - presentarlo como propio;
  - copiar, modificar o redistribuir su código fuente, o crear obras derivadas;
  - usarlo para entrenar modelos de inteligencia artificial.
- Las versiones oficiales se pueden compartir sin cambios y de forma gratuita, junto con su archivo `LICENSE`.

El texto completo está en [LICENSE](../LICENSE).
