use atelierflow::{api, db, nucleo};
use axum::{body::Body, http::Request, Router};
use serde_json::{json, Value};
use tower::ServiceExt;

fn temporal(nombre: &str) -> String {
    let ruta = std::env::temp_dir().join(format!("af-{nombre}-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&ruta);
    ruta.to_string_lossy().into_owned()
}

async fn post(app: &Router, ruta: &str, cuerpo: Value) -> u16 {
    let r = Request::post(ruta)
        .header("content-type", "application/json")
        .body(Body::from(cuerpo.to_string()))
        .unwrap();
    app.clone().oneshot(r).await.unwrap().status().as_u16()
}

#[test]
fn t1_lo_guardado_se_lee_igual() {
    let ruta = temporal("t1");
    let id = db::crear(&db::abrir(&ruta).unwrap(), "Ana", "999", "Novia", "2030-01-01").unwrap().id;
    let f = db::leer(&db::abrir(&ruta).unwrap(), id).unwrap();
    assert_eq!((f.clienta.as_str(), f.estado.as_str(), f.total, f.pagado), ("Ana", "Solicitado", 0, 0));
}

#[test]
fn t2_pagos_simultaneos_no_superan_el_total() {
    let ruta = temporal("t2");
    let c = db::abrir(&ruta).unwrap();
    let id = db::crear(&c, "Ana", "999", "Novia", "2030-01-01").unwrap().id;
    c.execute("UPDATE pedidos SET estado='Presupuesto', total=1000 WHERE id=?1", [id]).unwrap();
    let hilos: Vec<_> = (0..20)
        .map(|_| {
            let ruta = ruta.clone();
            std::thread::spawn(move || {
                let mut c = db::abrir(&ruta).unwrap();
                db::aplicar(&mut c, id, |p| nucleo::pagar(p, 100)).is_ok()
            })
        })
        .collect();
    let aceptados = hilos.into_iter().map(|h| h.join().unwrap()).filter(|ok| *ok).count();
    assert_eq!(aceptados, 10);
    assert_eq!(db::leer(&c, id).unwrap().pagado, 1000);
}

#[tokio::test]
async fn t3_la_api_respeta_las_reglas() {
    let app = api::rutas(db::abrir(":memory:").unwrap());
    let nuevo = json!({"clienta": "Ana", "telefono": "999", "vestido": "Novia", "fecha_entrega": "2030-01-01"});
    assert_eq!(post(&app, "/api/pedidos", nuevo).await, 200);
    let avanzar = "/api/pedidos/1/avanzar";
    let pagar = "/api/pedidos/1/pagar";
    let ir = |e: &str| json!({ "estado": e });
    let monto = |m: u64| json!({ "centimos": m });

    assert_eq!(post(&app, avanzar, ir("Entregado")).await, 409); // R1
    for e in ["Diseno", "Medidas", "Presupuesto"] {
        assert_eq!(post(&app, avanzar, ir(e)).await, 200);
    }
    assert_eq!(post(&app, "/api/pedidos/1/presupuestar", monto(100_000)).await, 200);
    assert_eq!(post(&app, pagar, monto(49_999)).await, 200);
    assert_eq!(post(&app, avanzar, ir("Confeccion")).await, 409); // R2
    assert_eq!(post(&app, pagar, monto(1)).await, 200);
    for e in ["Confeccion", "Pruebas", "Confeccion", "Pruebas", "Terminado"] {
        assert_eq!(post(&app, avanzar, ir(e)).await, 200); // R5
    }
    assert_eq!(post(&app, avanzar, ir("Entregado")).await, 409); // R3
    assert_eq!(post(&app, pagar, monto(50_001)).await, 409); // R4
    assert_eq!(post(&app, pagar, monto(0)).await, 409); // R4
    assert_eq!(post(&app, pagar, monto(50_000)).await, 200);
    assert_eq!(post(&app, avanzar, ir("Entregado")).await, 200);
    assert_eq!(post(&app, avanzar, ir("Cancelado")).await, 409); // R7
    assert_eq!(post(&app, "/api/pedidos/99/pagar", monto(1)).await, 404);
}

#[test]
fn t6_atrasos_segun_la_fecha_de_hoy() {
    let c = db::abrir(":memory:").unwrap();
    let hoy: String = c.query_row("SELECT date('now', '-5 hours')", [], |r| r.get(0)).unwrap();
    let ver = |fecha: &str| {
        let f = db::crear(&c, "Ana", "999", "Novia", fecha).unwrap();
        (f.atrasado, f.por_vencer)
    };
    assert_eq!(ver("2020-01-01"), (true, false));
    assert_eq!(ver(&hoy), (false, true));
    assert_eq!(ver("2099-01-01"), (false, false));
    assert!(!db::fecha_valida(&c, "2026-02-30").unwrap());
    assert!(!db::fecha_valida(&c, "manana").unwrap());
}
