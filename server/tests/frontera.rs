use atelierflow::{api, db};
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
                db::pagar(&mut c, id, 100).is_ok()
            })
        })
        .collect();
    let aceptados = hilos.into_iter().map(|h| h.join().unwrap()).filter(|ok| *ok).count();
    assert_eq!(aceptados, 10);
    let f = db::leer(&c, id).unwrap();
    assert_eq!(f.pagado, 1000);
    assert_eq!(f.pagos.iter().map(|p| p.centimos).sum::<u64>(), 1000);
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

#[tokio::test]
async fn t7_historial_y_anulacion() {
    let app = api::rutas(db::abrir(":memory:").unwrap());
    let nuevo = json!({"clienta": "Ana", "telefono": "999", "vestido": "Novia", "fecha_entrega": "2030-01-01"});
    post(&app, "/api/pedidos", nuevo).await;
    for e in ["Diseno", "Medidas", "Presupuesto"] {
        post(&app, "/api/pedidos/1/avanzar", json!({ "estado": e })).await;
    }
    post(&app, "/api/pedidos/1/presupuestar", json!({"centimos": 1000})).await;
    for m in [500, 200] {
        assert_eq!(post(&app, "/api/pedidos/1/pagar", json!({ "centimos": m })).await, 200);
    }
    post(&app, "/api/pedidos/1/avanzar", json!({"estado": "Confeccion"})).await;
    let anular = |n: u32| format!("/api/pedidos/1/pagos/{n}/anular");
    assert_eq!(post(&app, &anular(1), json!({})).await, 409); // R12
    assert_eq!(post(&app, &anular(2), json!({})).await, 200); // R10
    assert_eq!(post(&app, &anular(2), json!({})).await, 409); // R10: una sola vez
    assert_eq!(post(&app, &anular(99), json!({})).await, 404);
}

#[test]
fn t8_las_medidas_anteriores_se_conservan() {
    let c = db::abrir(":memory:").unwrap();
    let id = db::crear(&c, "Ana", "999", "Novia", "2030-01-01").unwrap().id;
    c.execute("UPDATE pedidos SET estado='Medidas' WHERE id=?1", [id]).unwrap();
    let medida = |busto: f64| db::Medida {
        fecha: String::new(), busto, cintura: 70.0, cadera: 95.0, largo: 140.0, notas: String::new(),
    };
    db::agregar_medidas(&c, id, &medida(90.0)).ok().unwrap();
    let f = db::agregar_medidas(&c, id, &medida(92.0)).ok().unwrap();
    assert_eq!(f.medidas.iter().map(|m| m.busto).collect::<Vec<_>>(), vec![92.0, 90.0]);
}

#[tokio::test]
async fn t9_inventario_y_catalogo() {
    let ruta = temporal("t9");
    let app = api::rutas(db::abrir(&ruta).unwrap());
    let c = db::abrir(&ruta).unwrap();
    let pedido = json!({"clienta": "Ana", "telefono": "999", "vestido": "Novia", "fecha_entrega": "2030-01-01"});
    post(&app, "/api/pedidos", pedido).await;
    post(&app, "/api/materiales", json!({"nombre": "Encaje", "unidad": "cm", "minimo": 100})).await;
    post(&app, "/api/materiales/1/ingresar", json!({"cantidad": 500})).await;
    let mover = |accion: &str, n: u64| json!({"pedido_id": 1, "accion": accion, "cantidad": n});
    let ruta_m = "/api/materiales/1/reserva";
    assert_eq!(post(&app, ruta_m, mover("reservar", 501)).await, 409); // R15
    assert_eq!(post(&app, ruta_m, mover("reservar", 450)).await, 200);
    assert!(atelierflow::inventario::leer(&c, 1).unwrap().bajo); // R18
    assert_eq!(post(&app, ruta_m, mover("consumir", 451)).await, 409); // R16
    assert_eq!(post(&app, ruta_m, mover("consumir", 200)).await, 200);
    post(&app, "/api/pedidos/1/avanzar", json!({"estado": "Cancelado"})).await; // R17
    let m = atelierflow::inventario::leer(&c, 1).unwrap();
    assert_eq!((m.stock, m.reservado), (300, 0));
    assert_eq!(post(&app, ruta_m, mover("reservar", 1)).await, 409); // S7

    let mut modelo = json!({"nombre": "Sirena", "tipo": "Novia", "tela": "Satin", "foto": "javascript:x"});
    assert_eq!(post(&app, "/api/modelos", modelo.clone()).await, 400);
    modelo["foto"] = json!("");
    assert_eq!(post(&app, "/api/modelos", modelo).await, 200); // R19
    assert_eq!(atelierflow::inventario::modelos(&c).unwrap().len(), 1);
}

#[tokio::test]
async fn t10_reglas_de_cierre() {
    let app = api::rutas(db::abrir(":memory:").unwrap());
    let pedido = json!({"clienta": "Ana", "telefono": "999", "vestido": "Novia", "fecha_entrega": "2030-01-01"});
    post(&app, "/api/pedidos", pedido).await;
    post(&app, "/api/materiales", json!({"nombre": "Encaje", "unidad": "cm", "minimo": 0})).await;
    post(&app, "/api/materiales/1/ingresar", json!({"cantidad": 500})).await;
    let medidas = || json!({"busto": 90, "cintura": 70, "cadera": 95, "largo": 140});
    let material = || json!({"pedido_id": 1, "accion": "reservar", "cantidad": 10});
    let ir = |e: &str| json!({ "estado": e });
    let monto = |m: u64| json!({ "centimos": m });
    let (m, av, pg) = ("/api/pedidos/1/medidas", "/api/pedidos/1/avanzar", "/api/pedidos/1/pagar");
    let anular = "/api/pedidos/1/pagos/1/anular";

    assert_eq!(post(&app, m, medidas()).await, 409); // R20
    post(&app, av, ir("Diseno")).await;
    post(&app, av, ir("Medidas")).await;
    assert_eq!(post(&app, m, medidas()).await, 200);
    post(&app, av, ir("Presupuesto")).await;
    post(&app, "/api/pedidos/1/presupuestar", monto(1000)).await;
    post(&app, pg, monto(600)).await;
    post(&app, av, ir("Confeccion")).await;
    assert_eq!(post(&app, m, medidas()).await, 409);
    post(&app, av, ir("Pruebas")).await;
    assert_eq!(post(&app, m, medidas()).await, 200);
    post(&app, av, ir("Terminado")).await;
    // terminado con deuda: solo cobrar o cancelar
    assert_eq!(post(&app, anular, json!({})).await, 409);
    assert_eq!(post(&app, m, medidas()).await, 409);
    assert_eq!(post(&app, "/api/materiales/1/reserva", material()).await, 409);
    assert_eq!(post(&app, pg, monto(400)).await, 200);
    // terminado y pagado: solo entregar
    assert_eq!(post(&app, av, ir("Cancelado")).await, 409); // R21
    assert_eq!(post(&app, anular, json!({})).await, 409);
    assert_eq!(post(&app, av, ir("Entregado")).await, 200);
    assert_eq!(post(&app, m, medidas()).await, 409); // R22
    assert_eq!(post(&app, "/api/materiales/1/reserva", material()).await, 409);
}
