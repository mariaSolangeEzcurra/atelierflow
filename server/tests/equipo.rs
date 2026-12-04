use atelierflow::equipo;
use axum::{body::Body, http::Request, Router};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

async fn llamar(app: &Router, metodo: &str, ruta: &str, sesion: &str, cuerpo: Value) -> (u16, Value, String) {
    let r = Request::builder().method(metodo).uri(ruta)
        .header("content-type", "application/json")
        .header("cookie", sesion)
        .body(Body::from(cuerpo.to_string())).unwrap();
    let resp = app.clone().oneshot(r).await.unwrap();
    let codigo = resp.status().as_u16();
    let cookie = resp.headers().get("set-cookie")
        .map(|v| v.to_str().unwrap().split(';').next().unwrap().to_string()).unwrap_or_default();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (codigo, serde_json::from_slice(&bytes).unwrap_or(Value::Null), cookie)
}

async fn entrar(app: &Router, usuario: &str) -> String {
    llamar(app, "POST", "/api/login", "", json!({"usuario": usuario, "clave": "clave-de-prueba"})).await.2
}

#[tokio::test]
async fn t11_sesiones_roles_citas_y_reportes() {
    let ruta = std::env::temp_dir().join(format!("af-equipo-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&ruta);
    let app = equipo::app(ruta.to_str().unwrap()).unwrap();
    let alta = |u: &str, rol: &str| json!({"nombre": u, "usuario": u, "clave": "clave-de-prueba", "rol": rol});

    assert_eq!(llamar(&app, "GET", "/api/pedidos", "", Value::Null).await.0, 401);
    assert_eq!(llamar(&app, "POST", "/api/instalar", "", alta("jefa", "")).await.0, 200);
    assert_eq!(llamar(&app, "POST", "/api/instalar", "", alta("otra", "")).await.0, 409);
    let jefa = entrar(&app, "jefa").await;
    for (u, rol) in [("asesora", "asesora"), ("costurera", "costurera")] {
        assert_eq!(llamar(&app, "POST", "/api/usuarios", &jefa, alta(u, rol)).await.0, 200);
    }
    let asesora = entrar(&app, "asesora").await;
    let costurera = entrar(&app, "costurera").await;

    let pedido = json!({"clienta": "Ana", "telefono": "9", "vestido": "Novia", "fecha_entrega": "2030-01-01"});
    assert_eq!(llamar(&app, "POST", "/api/pedidos", &costurera, pedido.clone()).await.0, 403);
    assert_eq!(llamar(&app, "POST", "/api/pedidos", &asesora, pedido).await.0, 200);

    assert_eq!(llamar(&app, "GET", "/api/reportes", &asesora, Value::Null).await.0, 403);
    assert_eq!(llamar(&app, "GET", "/api/reportes", &costurera, Value::Null).await.0, 403);
    assert_eq!(llamar(&app, "GET", "/api/reportes", &jefa, Value::Null).await.0, 200);
    assert_eq!(llamar(&app, "POST", "/api/usuarios", &asesora, alta("x", "asesora")).await.0, 403);

    let cita = |hora: &str| json!({"pedido_id": 1, "persona_id": 3, "tipo": "prueba", "inicio": hora});
    let c = "/api/citas";
    assert_eq!(llamar(&app, "POST", c, &asesora, cita("2030-01-01T10:00")).await.0, 200);
    assert_eq!(llamar(&app, "POST", c, &asesora, cita("2030-01-01T10:59")).await.0, 409); // R23
    assert_eq!(llamar(&app, "POST", c, &asesora, cita("2030-01-01T09:01")).await.0, 409);
    assert_eq!(llamar(&app, "POST", c, &asesora, cita("2030-01-01T11:00")).await.0, 200);
    assert_eq!(llamar(&app, "POST", "/api/citas/1/cancelar", &asesora, json!({})).await.0, 200);
    assert_eq!(llamar(&app, "POST", c, &asesora, cita("2030-01-01T10:00")).await.0, 200); // R24
    assert_eq!(llamar(&app, "POST", c, &asesora, cita("manana")).await.0, 400);

    let asignar = json!({"usuario_id": 3});
    assert_eq!(llamar(&app, "POST", "/api/pedidos/1/costurera", &asesora, asignar).await.0, 200);
    let nota = json!({"tipo": "incidencia", "texto": "Falta encaje"});
    assert_eq!(llamar(&app, "POST", "/api/pedidos/1/notas", &costurera, nota).await.0, 200);

    // la costurera no recibe montos
    llamar(&app, "POST", "/api/pedidos/1/avanzar", &asesora, json!({"estado": "Diseno"})).await;
    let (_, lista, _) = llamar(&app, "GET", "/api/pedidos", &costurera, Value::Null).await;
    assert_eq!(lista[0]["pagos"], json!([]));
    assert_eq!(lista[0]["total"], json!(0));

    assert_eq!(llamar(&app, "POST", "/api/salir", &jefa, json!({})).await.0, 200);
    assert_eq!(llamar(&app, "GET", "/api/reportes", &jefa, Value::Null).await.0, 401);
}
