//! Pruebas de `fiserr-cli` ejecutando el programa real.

use std::process::Command;

use serde_json::Value;

fn cli(args: &[&str], stdin: Option<&str>) -> (bool, Value) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_fiserr-cli"));
    cmd.args(args);
    let out = if let Some(input) = stdin {
        use std::io::Write;
        let mut child = cmd.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        child.wait_with_output().unwrap()
    } else {
        cmd.output().unwrap()
    };
    let text = String::from_utf8(out.stdout).unwrap();
    (out.status.success(), serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}: {text}")))
}

#[test]
fn errores_from_stdin() {
    let input = r#"{
        "nombre": "g", "unidad": "m/s^2", "ecuacion": "4*pi^2*L/T^2",
        "variables": { "L": [1.0, 0.001], "T": { "valor": 2.007, "sigma": 0.005 } },
        "metodo": "monte_carlo", "muestras": 20000
    }"#;
    let (ok, v) = cli(&["errores", "-"], Some(input));
    assert!(ok, "{v}");
    assert_eq!(v["resultado"], "g = 9,80 ± 0,05 m/s^2");
    assert_eq!(v["metodo"], "monte_carlo");
    assert_eq!(v["metodos"].as_array().unwrap().len(), 5);
    assert_eq!(v["derivadas"]["T"], "-8*pi^2*L/T^3");
    assert!(v["funcion_error"].as_str().unwrap().starts_with("sqrt("));
    assert!(v["presupuesto"][1]["aporte_pct"].as_f64().unwrap() > 95.0);
}

#[test]
fn errores_with_constants_and_bad_input() {
    let input = r#"{ "ecuacion": "k*x", "variables": { "x": [2, 0.1] }, "constantes": { "k": 3 }, "coma_decimal": false }"#;
    let (ok, v) = cli(&["errores", "-"], Some(input));
    assert!(ok);
    assert_eq!(v["resultado"], "f = 6.00 ± 0.30");

    let (ok, v) = cli(&["errores", "-"], Some(r#"{ "ecuacion": "x*y", "variables": { "x": [1, 0.1] } }"#));
    assert!(!ok);
    assert!(v["error"].as_str().unwrap().contains("nombres sin definir: y"), "{v}");
    let (ok, v) = cli(&["errores", "-"], Some(r#"{ "ecuacion": "x", "variabels": {} }"#));
    assert!(!ok);
    assert!(v["error"].as_str().unwrap().contains("variabels"), "{v}");
}

#[test]
fn template_is_valid_input() {
    let (ok, template) = cli(&["plantilla"], None);
    assert!(ok);
    let (ok, v) = cli(&["errores", "-"], Some(&template.to_string()));
    assert!(ok, "{v}");
    assert_eq!(v["magnitud"], "g");
}

/// Conversación MCP completa por stdio, como la haría una aplicación de IA.
#[test]
fn mcp_server_session() {
    use std::io::Write;
    let messages = [
        serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": { "name": "prueba", "version": "1" } } }),
        serde_json::json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        serde_json::json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
        serde_json::json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "propagar_errores", "arguments": {
            "nombre": "g", "unidad": "m/s^2", "ecuacion": "4*pi^2*L/T^2", "variables": { "L": [1.0, 0.001], "T": [2.007, 0.005] } } } }),
        serde_json::json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": { "name": "plantilla", "arguments": {} } }),
        serde_json::json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": { "name": "propagar_errores", "arguments": { "ecuacion": "a*" } } }),
        serde_json::json!({ "jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": { "name": "ajustar_modelo", "arguments": {} } }),
        serde_json::json!({ "jsonrpc": "2.0", "id": 7, "method": "no/existe" }),
    ];
    let mut child = Command::new(env!("CARGO_BIN_EXE_fiserr-cli"))
        .arg("mcp")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    {
        let mut stdin = child.stdin.take().unwrap();
        for m in &messages {
            writeln!(stdin, "{m}").unwrap();
        }
    }
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let replies: Vec<Value> = String::from_utf8(out.stdout).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    // La notificación no tiene respuesta: 7 respuestas para 8 mensajes, en orden.
    assert_eq!(replies.iter().map(|r| r["id"].as_i64().unwrap()).collect::<Vec<_>>(), [1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(replies[0]["result"]["protocolVersion"], "2025-03-26");
    assert_eq!(replies[0]["result"]["serverInfo"]["name"], "fiserr");
    let names: Vec<&str> = replies[1]["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["propagar_errores", "plantilla"]);
    let payload = |i: usize| -> Value { serde_json::from_str(replies[i]["result"]["content"][0]["text"].as_str().unwrap()).unwrap() };
    assert_eq!(replies[2]["result"]["isError"], false);
    assert_eq!(payload(2)["resultado"], "g = 9,80 ± 0,05 m/s^2");
    assert_eq!(payload(3)["ecuacion"], "4*pi^2*L/T^2");
    assert_eq!(replies[4]["result"]["isError"], true);
    assert!(payload(4)["error"].as_str().unwrap().len() > 5);
    assert_eq!(replies[5]["error"]["code"], -32602);
    assert_eq!(replies[6]["error"]["code"], -32601);
}
