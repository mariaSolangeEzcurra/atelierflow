use crate::{db, inventario, nucleo};
use axum::{extract::{Path, State}, http::StatusCode, routing::{get, post}, Json, Router};
use rusqlite::Connection;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

type Base = Arc<Mutex<Connection>>;
type Error = (StatusCode, Json<Value>);
type Respuesta = Result<Json<db::Fila>, Error>;
const MAXIMO: u64 = 100_000_000_000;

#[derive(Deserialize)]
struct Nuevo { clienta: String, telefono: String, vestido: String, fecha_entrega: String }
#[derive(Deserialize)]
struct Cambio { estado: String }
#[derive(Deserialize)]
struct Monto { centimos: u64 }

fn error(codigo: StatusCode, mensaje: &str) -> Error {
    (codigo, Json(json!({ "error": mensaje })))
}

fn traducir(f: db::Fallo) -> Error {
    match f {
        db::Fallo::NoExiste => error(StatusCode::NOT_FOUND, "El pedido no existe"),
        db::Fallo::Rechazado => error(StatusCode::CONFLICT, "Operacion no permitida por las reglas del pedido"),
        db::Fallo::Base(e) => {
            eprintln!("error de base de datos: {e}");
            error(StatusCode::INTERNAL_SERVER_ERROR, "Error interno")
        }
    }
}

async fn listar(State(b): State<Base>) -> Result<Json<Vec<db::Fila>>, Error> {
    let c = b.lock().unwrap();
    db::listar(&c).map(Json).map_err(|e| traducir(e.into()))
}

async fn crear(State(b): State<Base>, Json(n): Json<Nuevo>) -> Respuesta {
    if [&n.clienta, &n.telefono, &n.vestido].iter().any(|t| t.trim().is_empty()) {
        return Err(error(StatusCode::BAD_REQUEST, "Complete todos los datos"));
    }
    let c = b.lock().unwrap();
    if !db::fecha_valida(&c, &n.fecha_entrega).map_err(|e| traducir(e.into()))? {
        return Err(error(StatusCode::BAD_REQUEST, "Fecha de entrega no valida"));
    }
    db::crear(&c, n.clienta.trim(), n.telefono.trim(), n.vestido.trim(), &n.fecha_entrega)
        .map(Json)
        .map_err(|e| traducir(e.into()))
}

async fn avanzar(State(b): State<Base>, Path(id): Path<i64>, Json(x): Json<Cambio>) -> Respuesta {
    let destino = db::estado_de(&x.estado)
        .ok_or_else(|| error(StatusCode::BAD_REQUEST, "Estado desconocido"))?;
    let mut c = b.lock().unwrap();
    db::aplicar(&mut c, id, |p| nucleo::avanzar(p, destino)).map(Json).map_err(traducir)
}

async fn pagar(State(b): State<Base>, Path(id): Path<i64>, Json(m): Json<Monto>) -> Respuesta {
    let mut c = b.lock().unwrap();
    db::pagar(&mut c, id, m.centimos).map(Json).map_err(traducir)
}

async fn presupuestar(State(b): State<Base>, Path(id): Path<i64>, Json(m): Json<Monto>) -> Respuesta {
    if m.centimos > MAXIMO {
        return Err(error(StatusCode::BAD_REQUEST, "Monto demasiado grande"));
    }
    let mut c = b.lock().unwrap();
    db::aplicar(&mut c, id, |p| nucleo::presupuestar(p, m.centimos)).map(Json).map_err(traducir)
}

async fn anular(State(b): State<Base>, Path((id, pago)): Path<(i64, i64)>) -> Respuesta {
    let mut c = b.lock().unwrap();
    db::anular_pago(&mut c, id, pago).map(Json).map_err(traducir)
}

async fn medidas(State(b): State<Base>, Path(id): Path<i64>, Json(m): Json<db::Medida>) -> Respuesta {
    if [m.busto, m.cintura, m.cadera, m.largo].iter().any(|v| !(*v > 0.0 && *v <= 300.0)) {
        return Err(error(StatusCode::BAD_REQUEST, "Las medidas deben estar entre 0 y 300 cm"));
    }
    let c = b.lock().unwrap();
    db::agregar_medidas(&c, id, &m).map(Json).map_err(traducir)
}

const TOPE: u64 = 1_000_000_000;

#[derive(Deserialize)]
struct NuevoMaterial { nombre: String, unidad: String, minimo: u64 }
#[derive(Deserialize)]
struct Cantidad { cantidad: u64 }
#[derive(Deserialize)]
struct Movimiento { pedido_id: i64, cantidad: u64, accion: inventario::Accion }

fn revisar(n: u64) -> Result<(), Error> {
    if n > TOPE { Err(error(StatusCode::BAD_REQUEST, "Cantidad demasiado grande")) } else { Ok(()) }
}

async fn materiales(State(b): State<Base>) -> Result<Json<Vec<inventario::Existencia>>, Error> {
    let c = b.lock().unwrap();
    inventario::listar(&c).map(Json).map_err(|e| traducir(e.into()))
}

async fn crear_material(State(b): State<Base>, Json(m): Json<NuevoMaterial>) -> Result<Json<inventario::Existencia>, Error> {
    if m.nombre.trim().is_empty() || !["cm", "unidades"].contains(&m.unidad.as_str()) {
        return Err(error(StatusCode::BAD_REQUEST, "Datos del material no validos"));
    }
    revisar(m.minimo)?;
    let c = b.lock().unwrap();
    inventario::crear(&c, m.nombre.trim(), &m.unidad, m.minimo).map(Json).map_err(|e| traducir(e.into()))
}

async fn ingresar(State(b): State<Base>, Path(id): Path<i64>, Json(x): Json<Cantidad>) -> Result<Json<inventario::Existencia>, Error> {
    revisar(x.cantidad)?;
    let mut c = b.lock().unwrap();
    inventario::ingresar(&mut c, id, x.cantidad).map(Json).map_err(traducir)
}

async fn mover(State(b): State<Base>, Path(id): Path<i64>, Json(x): Json<Movimiento>) -> Result<Json<inventario::Existencia>, Error> {
    revisar(x.cantidad)?;
    let mut c = b.lock().unwrap();
    inventario::mover(&mut c, id, x.pedido_id, x.accion, x.cantidad).map(Json).map_err(traducir)
}

async fn modelos(State(b): State<Base>) -> Result<Json<Vec<inventario::Modelo>>, Error> {
    let c = b.lock().unwrap();
    inventario::modelos(&c).map(Json).map_err(|e| traducir(e.into()))
}

async fn crear_modelo(State(b): State<Base>, Json(m): Json<inventario::Modelo>) -> Result<Json<Value>, Error> {
    let foto = m.foto.trim();
    let enlace = foto.is_empty() || foto.starts_with("https://") || foto.starts_with("http://");
    if !enlace || [&m.nombre, &m.tipo, &m.tela].iter().any(|t| t.trim().is_empty()) {
        return Err(error(StatusCode::BAD_REQUEST, "Datos del modelo no validos"));
    }
    let c = b.lock().unwrap();
    inventario::crear_modelo(&c, &m).map_err(|e| traducir(e.into()))?;
    Ok(Json(json!({ "ok": true })))
}

pub fn rutas(conexion: Connection) -> Router {
    Router::new()
        .route("/api/pedidos", get(listar).post(crear))
        .route("/api/pedidos/{id}/avanzar", post(avanzar))
        .route("/api/pedidos/{id}/pagar", post(pagar))
        .route("/api/pedidos/{id}/presupuestar", post(presupuestar))
        .route("/api/pedidos/{id}/pagos/{pago}/anular", post(anular))
        .route("/api/pedidos/{id}/medidas", post(medidas))
        .route("/api/materiales", get(materiales).post(crear_material))
        .route("/api/materiales/{id}/ingresar", post(ingresar))
        .route("/api/materiales/{id}/reserva", post(mover))
        .route("/api/modelos", get(modelos).post(crear_modelo))
        .with_state(Arc::new(Mutex::new(conexion)))
}
