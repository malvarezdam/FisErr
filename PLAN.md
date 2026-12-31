# FisErr: arquitectura e historial

Calculadora de escritorio en **Rust + egui**: de una ecuación y sus mediciones obtiene el valor final con su error y la función del error, según la GUM.

## 1. Arquitectura

```mermaid
flowchart LR
    GUI["app.rs y gui/<br/>lista de cálculos y calculadora"] --> CFG[(PropagationConfig<br/>.fiserr.json)]
    CLI["ia/fiserr-cli<br/>JSON y servidor MCP"] --> CFG
    CFG --> MODEL["model/<br/>parser → AST · evaluación<br/>derivadas simbólicas · LaTeX"]
    MODEL --> PROP["propagation.rs<br/>lineal · segundo orden · Monte Carlo<br/>Kragten · cota máxima"]
    PROP --> ROUND["rounding.rs<br/>redondeo GUM/PDG"]
    ROUND --> GUI
    ROUND --> CLI
```

| Ruta | Contenido |
|---|---|
| `src/config.rs` | `PropagationConfig`: ecuación, variables (medidas o constantes), correlaciones, método y nivel de confianza. |
| `src/model/` | Parser propio, evaluación, derivadas simbólicas, simplificación y conversión a LaTeX. |
| `src/propagation.rs` | `propagate(&cfg)` calcula siempre los cinco métodos; `sigma_expression`, `sigma_latex` y `formula_latex` dan la función del error. |
| `src/rounding.rs` | `round_gum`: 1 o 2 cifras significativas según la regla del PDG. |
| `src/app.rs` | Ventana, menús, archivos `.fiserr.json` y lista de cálculos. |
| `src/gui/` | Calculadora, controles, fuentes y ventana «Acerca de». |
| `src/i18n.rs` | Textos en español e inglés. La preferencia se guarda en `%APPDATA%\FisErr\idioma.txt`. |

## 2. Decisiones técnicas

- **Ecuaciones:** sintaxis calculable con parser propio, para tener derivadas exactas. `log` es el logaritmo natural, `-x^2` es −(x²) y la potencia asocia a la derecha.
- **Métodos:**
  - lineal: GUM ec. 13, con covarianzas;
  - segundo orden: GUM §5.1.2, con derivadas 2.ª y 3.ª simbólicas y corrección del valor esperado;
  - Monte Carlo: GUM Suplemento 1, con cópula gaussiana para las correlaciones e intervalo por percentiles;
  - Kragten: diferencias centrales ±σ;
  - cota máxima: Σ|∂f/∂x|σ, que no es una σ.
- **Reproducibilidad:** Monte Carlo usa una semilla fija que se puede cambiar.
- **Redondeo:** regla del PDG (100–354 → 2 cifras, 355–949 → 1, 950–999 → sube a 1000).

## 3. Historial

- [x] **Primera versión** (dentro del repositorio `FisGraf-FisErr`)
  - App con lista de cálculos, archivo `.fiserr.json`, 6 ejemplos, coma decimal opcional y logo propio. Compartía la calculadora con la pestaña Propagación de FisGraf.
  - Función del error simbólica, con simplificador de fracciones.
- [x] **Versión 1.0** (noviembre de 2026): portable con `+crt-static`, manual en PDF, licencia propia, ventana «Acerca de» y herramienta para IA (`fisgraf-cli`, común con FisGraf).
- [x] **Español e inglés** (pedido del usuario, 2026-12-23): menú **Idioma / Language**, manual en inglés y punto decimal en inglés. `tests/idioma.rs` falla si queda un texto en español o un número con coma.
- [x] **FisErr en su propio repositorio** (pedido del usuario, 2026-12-28)
  - Conserva el historial de git del repositorio común. Ya no depende de `fisgraf`: tiene su copia de `model/`, la propagación, el redondeo, `i18n` y las piezas de interfaz que usa.
  - Herramienta propia `fiserr-cli`: comandos `errores` y `plantilla`, y servidor MCP con `propagar_errores` y `plantilla`. Skill, plugin y marketplace `fiserr`, con paquetes para Claude, Codex y Gemini.
  - Manual propio en español e inglés.
  - La preferencia de idioma dejó de ser común con FisGraf: hay que elegir inglés una vez más.
  - La versión sigue siendo 1.0.0.
- [x] **Repositorio de GitHub personalizado** (pedido del usuario, 2026-12-28)
  - README con cabecera propia (logo, insignias en el color de FisErr y enlaces directos), descripción, temas y etiquetas de issues propios.
- [x] **Dependencias con fallos conocidos** (pedido del usuario, 2026-12-31)
  - `serde_json` 1.0.158, `url` 2.5.9, `zbus` 5.19.2 y `zvariant` 5.15.2. Sin cambios en el código. Fuente: avisos RUSTSEC, consultados en OSV.
  - Release v1.0.0: se reemplazan el portable, `fiserr-cli.exe` y los tres zip de IA, con la huella SHA-256 nueva en SKILL.md. Una skill anterior sin el `.exe` ya no puede descargarlo: hay que actualizarla. La versión sigue siendo 1.0.0.
