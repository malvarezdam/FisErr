//! Controles reutilizables de la calculadora.

use crate::i18n::Tr;
use egui::{Color32, Response, Ui};

pub const ERROR_COLOR: Color32 = Color32::from_rgb(0xD0, 0x40, 0x40);
pub const OK_COLOR: Color32 = Color32::from_rgb(0x30, 0x9A, 0x50);
pub const WARN_COLOR: Color32 = Color32::from_rgb(0xC0, 0x80, 0x00);

/// Campo numérico con paso proporcional al valor (sirve igual para 9,8 que para 1e-6).
pub fn number(ui: &mut Ui, v: &mut f64) -> Response {
    let speed = (v.abs() * 0.005).max(1e-9);
    // Se muestra la forma más corta del número (0, 9.79, 1.5e-7), sin ceros de relleno.
    ui.add(egui::DragValue::new(v).speed(speed).custom_formatter(|v, _| {
        if v != 0.0 && (v.abs() >= 1e7 || v.abs() < 1e-4) { format!("{v:e}") } else { format!("{v}") }
    }))
}

fn name_of<T: PartialEq + Copy>(table: &[(T, Tr)], v: T) -> &'static str {
    table.iter().find(|(k, _)| *k == v).map_or("?", |(_, n)| n.get())
}

/// Nombre accesible (lectores de pantalla) para un control sin etiqueta propia.
pub fn accessible(response: &Response, kind: egui::Role, name: &str) {
    response.widget_info(|| egui::WidgetInfo::labeled(kind, true, name));
}

/// Lista desplegable a partir de una tabla (valor, nombre). `name` es su
/// nombre accesible.
pub fn combo<T: PartialEq + Copy>(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    name: &str,
    v: &mut T,
    table: &[(T, Tr)],
) {
    let r = egui::ComboBox::from_id_salt(id).selected_text(name_of(table, *v)).show_ui(ui, |ui| {
        for (k, label) in table {
            ui.selectable_value(v, *k, label.get());
        }
    });
    accessible(&r.response, egui::Role::ComboBox, name);
}
