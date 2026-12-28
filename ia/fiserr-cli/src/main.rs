// FisErr © 2026 Martín Álvarez de Araya. Todos los derechos reservados (ver LICENSE).
//! `fiserr-cli`: acceso por línea de comandos a la lógica de FisErr, pensado
//! para usarse desde scripts o por una IA como herramienta. Entrada y salida
//! en JSON (la entrada puede venir de un archivo o de la entrada estándar con `-`).
//!
//! ```text
//! fiserr-cli errores   <entrada.json|->   propagación de errores
//! fiserr-cli plantilla                    JSON de ejemplo
//! fiserr-cli mcp                          servidor MCP por stdio (ver mcp.rs)
//! ```

mod mcp;

use std::collections::BTreeMap;
use std::io::Read;

use anyhow::{Context, bail};
use fiserr::config::{Correlation, InputDistribution, PropagationConfig, PropagationMethod, PropagationVariable};
use fiserr::propagation::{ALL_METHODS, formula_latex, propagate, sigma_expression, sigma_latex};
use fiserr::rounding::{SigFigs, round_gum};
use serde::Deserialize;
use serde_json::{Value, json};

const AYUDA: &str = "fiserr-cli: propagación de errores desde la línea de comandos (JSON de entrada y de salida).
FisErr © 2026 Martín Álvarez de Araya. Uso gratuito citando al autor (ver LICENSE).

Uso:
  fiserr-cli errores <entrada.json | ->    Propaga errores: ecuación, variables medidas con σ y constantes.
  fiserr-cli plantilla                     Imprime un JSON de ejemplo para «errores».
  fiserr-cli mcp                           Servidor MCP por stdio, para aplicaciones de IA
                                           (Claude Desktop, Claude Code, Cursor, VS Code…).

La salida es JSON por la salida estándar. Si algo falla, se imprime {\"error\": \"…\"} y el código de salida es 1.";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("mcp") {
        if let Err(e) = mcp::serve() {
            eprintln!("fiserr-cli mcp: {e:#}");
            std::process::exit(1);
        }
        return;
    }
    match run(&args) {
        Ok(v) => println!("{}", serde_json::to_string_pretty(&v).expect("JSON")),
        Err(e) => {
            println!("{}", serde_json::to_string_pretty(&json!({ "error": format!("{e:#}") })).expect("JSON"));
            std::process::exit(1);
        }
    }
}

fn run(args: &[String]) -> anyhow::Result<Value> {
    let cmd = args.first().map(String::as_str).unwrap_or("ayuda");
    match cmd {
        "errores" => errores(&read_input(args.get(1))?),
        "plantilla" => plantilla(args.get(1).map(String::as_str).unwrap_or("errores")),
        "ayuda" | "-h" | "--help" => {
            println!("{AYUDA}");
            std::process::exit(0);
        }
        other => bail!("comando desconocido «{other}». Usa: errores, plantilla, mcp o ayuda"),
    }
}

fn read_input(arg: Option<&String>) -> anyhow::Result<String> {
    match arg.map(String::as_str) {
        None => bail!("falta el archivo JSON de entrada (o «-» para leer de la entrada estándar)"),
        Some("-") => {
            let mut s = String::new();
            std::io::stdin().read_to_string(&mut s)?;
            Ok(s)
        }
        Some(p) => std::fs::read_to_string(p).with_context(|| format!("no se pudo leer {p}")),
    }
}

// ---------------------------------------------------------------- errores

/// Una variable medida: `[valor, sigma]` o un objeto con más detalles.
#[derive(Deserialize)]
#[serde(untagged)]
enum VarIn {
    Pair(f64, f64),
    Full {
        valor: f64,
        sigma: f64,
        #[serde(default)]
        distribucion: Option<String>,
        #[serde(default)]
        unidad: Option<String>,
        #[serde(default)]
        latex: Option<String>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CorrIn {
    a: String,
    b: String,
    rho: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ErroresIn {
    #[serde(default = "default_name")]
    nombre: String,
    #[serde(default)]
    unidad: String,
    #[serde(default)]
    latex: String,
    ecuacion: String,
    #[serde(default)]
    variables: BTreeMap<String, VarIn>,
    #[serde(default)]
    constantes: BTreeMap<String, f64>,
    #[serde(default)]
    correlaciones: Vec<CorrIn>,
    #[serde(default)]
    metodo: Option<String>,
    #[serde(default)]
    nivel: Option<f64>,
    #[serde(default)]
    muestras: Option<u32>,
    #[serde(default = "yes")]
    coma_decimal: bool,
}

fn default_name() -> String {
    "f".into()
}

fn yes() -> bool {
    true
}

fn propagation_method(s: &str) -> anyhow::Result<PropagationMethod> {
    Ok(match s {
        "lineal" => PropagationMethod::Linear,
        "segundo_orden" => PropagationMethod::SecondOrder,
        "monte_carlo" => PropagationMethod::MonteCarlo,
        "kragten" => PropagationMethod::Kragten,
        "cota_maxima" => PropagationMethod::MaxBound,
        other => bail!("método «{other}» desconocido: lineal, segundo_orden, monte_carlo, kragten o cota_maxima"),
    })
}

fn propagation_method_name(m: PropagationMethod) -> &'static str {
    match m {
        PropagationMethod::Linear => "lineal",
        PropagationMethod::SecondOrder => "segundo_orden",
        PropagationMethod::MonteCarlo => "monte_carlo",
        PropagationMethod::Kragten => "kragten",
        PropagationMethod::MaxBound => "cota_maxima",
    }
}

fn errores(input: &str) -> anyhow::Result<Value> {
    let inp: ErroresIn = serde_json::from_str(input).context("JSON de entrada inválido para «errores»")?;
    let mut variables = Vec::new();
    for (name, v) in &inp.variables {
        let var = match v {
            VarIn::Pair(valor, sigma) => PropagationVariable { name: name.clone(), value: *valor, sigma: *sigma, ..Default::default() },
            VarIn::Full { valor, sigma, distribucion, unidad, latex } => PropagationVariable {
                name: name.clone(),
                value: *valor,
                sigma: *sigma,
                distribution: match distribucion.as_deref() {
                    None | Some("normal") => InputDistribution::Normal,
                    Some("uniforme") => InputDistribution::Uniform,
                    Some("triangular") => InputDistribution::Triangular,
                    Some(o) => bail!("distribución «{o}» desconocida: normal, uniforme o triangular"),
                },
                unit: unidad.clone().unwrap_or_default(),
                latex: latex.clone().unwrap_or_default(),
                ..Default::default()
            },
        };
        variables.push(var);
    }
    for (name, value) in &inp.constantes {
        variables.push(PropagationVariable { name: name.clone(), value: *value, constant: true, ..Default::default() });
    }
    let mut cfg = PropagationConfig {
        name: inp.nombre.clone(),
        unit: inp.unidad.clone(),
        latex: inp.latex.clone(),
        expression: inp.ecuacion.clone(),
        variables,
        correlations: inp.correlaciones.iter().map(|c| Correlation { a: c.a.clone(), b: c.b.clone(), rho: c.rho }).collect(),
        ..Default::default()
    };
    if let Some(m) = &inp.metodo {
        cfg.method = propagation_method(m)?;
    }
    if let Some(n) = inp.nivel {
        cfg.confidence_level = n;
    }
    if let Some(s) = inp.muestras {
        cfg.samples = s;
    }
    let report = propagate(&cfg)?;
    let comma = inp.coma_decimal;
    let r = report.get(cfg.method);
    let rounded = round_gum(r.value, r.sigma, SigFigs::Auto, None);
    let methods: Vec<Value> = ALL_METHODS
        .iter()
        .map(|m| {
            let x = report.get(*m);
            json!({ "metodo": propagation_method_name(*m), "valor": x.value, "sigma": x.sigma, "intervalo": [x.interval.0, x.interval.1] })
        })
        .collect();
    let budget: Vec<Value> = report
        .budget
        .iter()
        .map(|b| json!({ "variable": b.name, "valor": b.value, "sigma": b.sigma, "sensibilidad": b.sensitivity, "aporte_pct": b.percent }))
        .collect();
    let derivs: BTreeMap<&str, String> = report.derivatives.iter().map(|(n, d)| (n.as_str(), d.to_string())).collect();
    Ok(json!({
        "magnitud": cfg.name,
        "unidad": cfg.unit,
        "metodo": propagation_method_name(cfg.method),
        "valor": r.value,
        "sigma": r.sigma,
        "error_relativo_pct": if r.value != 0.0 { 100.0 * r.sigma / r.value.abs() } else { f64::NAN },
        "resultado": format!("{} = {} {}", cfg.name, rounded.plain(comma), cfg.unit).trim_end(),
        "resultado_latex": fiserr::gui::result_latex(&cfg, &report, comma),
        "nivel_confianza": cfg.confidence_level,
        "factor_cobertura": report.coverage_factor,
        "intervalo": [r.interval.0, r.interval.1],
        "funcion": cfg.expression,
        "funcion_error": sigma_expression(&cfg, &report).to_string(),
        "funcion_error_latex": sigma_latex(&cfg, &report, comma),
        "formula_latex": formula_latex(&cfg, &report, comma),
        "derivadas": derivs,
        "metodos": methods,
        "presupuesto": budget,
        "avisos": report.warnings,
    }))
}

// ---------------------------------------------------------------- plantillas

fn plantilla(cmd: &str) -> anyhow::Result<Value> {
    Ok(match cmd {
        "errores" => json!({
            "nombre": "g",
            "unidad": "m/s^2",
            "ecuacion": "4*pi^2*L/T^2",
            "variables": {
                "L": { "valor": 1.000, "sigma": 0.0003, "distribucion": "uniforme", "unidad": "m" },
                "T": [2.007, 0.005]
            },
            "constantes": {},
            "correlaciones": [],
            "metodo": "lineal",
            "nivel": 0.95,
            "coma_decimal": true
        }),
        other => bail!("plantilla «{other}» desconocida: errores"),
    })
}
