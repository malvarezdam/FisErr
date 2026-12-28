//! Piezas de la interfaz: la calculadora, sus controles y la ventana «Acerca de».

pub mod about;
pub mod calculator;
pub mod fonts;
pub mod names;
pub mod text;
pub mod widgets;

pub use calculator::{result_latex, result_text, sync_variables};
