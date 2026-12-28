// FisErr © 2026 Martín Álvarez de Araya. Todos los derechos reservados (ver LICENSE).
//! FisErr: calculadora de propagación de errores (GUM).
//!
//! - [`propagation`]: los cinco métodos, el presupuesto y la función del error.
//! - [`model`]: ecuaciones, derivadas simbólicas y conversión a LaTeX.
//! - [`rounding`]: redondeo de resultados según la GUM.
//! - [`gui`] y [`app`]: la aplicación.

#[macro_use]
pub mod i18n;
pub mod app;
pub mod config;
pub mod examples;
pub mod gui;
pub mod model;
pub mod propagation;
pub mod rounding;

pub use app::{ErrorFile, FILE_EXTENSION, FisErrApp};
