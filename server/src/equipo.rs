//! Usuarios, sesiones, citas, taller y reportes. No verificado salvo las decisiones del nucleo.
use crate::{api, db, nucleo};
use crate::nucleo::{Permiso, Rol};
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use axum::body::{to_bytes, Body};
use axum::extract::{Path, Request, State};
use axum::http::{header, Method, StatusCode};
use axum::middleware::{from_fn_with_state, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use rand_core::{OsRng, RngCore};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const DURACION: Duration = Duration::from_secs(8 * 3600);

#[derive(Clone)]
struct Usuario { id: i64, nombre: String, rol: String }

struct Datos { base: Connection, sesiones: HashMap<String, (Usuario, Instant)> }
type Estado = Arc<Mutex<Datos>>;
type Resultado = Result<Json<Value>, (StatusCode, Json<Value>)>;

fn fallo(codigo: StatusCode, mensaje: &str) -> (StatusCode, Json<Value>) {
    (codigo, Json(json!({ "error": mensaje })))
}
fn interno(e: rusqlite::Error) -> (StatusCode, Json<Value>) {
    eprintln!("error de base de datos: {e}");
    fallo(StatusCode::INTERNAL_SERVER_ERROR, "Error interno")
}
fn rechazado(mensaje: &str) -> (StatusCode, Json<Value>) { fallo(StatusCode::CONFLICT, mensaje) }

fn rol_de(r: &str) -> Option<Rol> {
    match r {
        "administradora" => Some(Rol::Administradora),
        "asesora" => Some(Rol::Asesora),
        "costurera" => Some(Rol::Costurera),
        _ => None,
    }
}

fn puede(u: &Usuario, p: Permiso) -> bool {
    rol_de(&u.rol).map_or(false, |r| nucleo::autorizado(r, p))
}

fn permisos(u: &Usuario) -> Value {
    json!({
        "id": u.id, "nombre": u.nombre, "rol": u.rol,
        "pedidos": puede(u, Permiso::Pedidos), "dinero": puede(u, Permiso::VerDinero),
        "catalogo": puede(u, Permiso::Catalogo), "citas": puede(u, Permiso::Citas),
        "asignar": puede(u, Permiso::Asignar), "reportes": puede(u, Permiso::VerReportes),
        "usuarios": puede(u, Permiso::GestionarUsuarios)
    })
}

// T8: que permiso exige cada ruta. Lo no listado queda solo para la administradora.
fn requiere(m: &Method, ruta: &str) -> Permiso {
    let lectura = m == Method::GET;
    let p: Vec<&str> = ruta.trim_start_matches("/api/").split('/').collect();
    match (lectura, p.as_slice()) {
        (_, ["salir"]) => Permiso::Consultar,
        (_, ["reportes"]) => Permiso::VerReportes,
        (true, ["usuarios"]) => Permiso::Consultar,
        (_, ["usuarios"]) => Permiso::GestionarUsuarios,
        (true, _) => Permiso::Consultar,
        (_, ["pedidos"]) => Permiso::Pedidos,
        (_, ["pedidos", _, "medidas"]) => Permiso::Medidas,
        (_, ["pedidos", _, "costurera"]) => Permiso::Asignar,
        (_, ["pedidos", _, "notas"]) => Permiso::Avances,
        (_, ["pedidos", ..]) => Permiso::Pedidos,
        (_, ["materiales", ..]) => Permiso::Materiales,
        (_, ["modelos"]) => Permiso::Catalogo,
        (_, ["citas", ..]) => Permiso::Citas,
        _ => Permiso::GestionarUsuarios,
    }
}

fn ficha(r: &Request) -> Option<String> {
    let c = r.headers().get(header::COOKIE)?.to_str().ok()?;
    c.split(';').find_map(|x| x.trim().strip_prefix("sesion=")).map(str::to_string)
}

fn usuario_de(e: &Estado, ficha: Option<String>) -> Option<Usuario> {
    let d = e.lock().unwrap();
    let (u, desde) = d.sesiones.get(&ficha?)?;
    (desde.elapsed() < DURACION).then(|| u.clone())
}

fn ocultar_dinero(v: &mut Value) {
    match v {
        Value::Array(a) => a.iter_mut().for_each(ocultar_dinero),
        Value::Object(o) if o.contains_key("pagado") => {
            o.insert("total".into(), json!(0));
            o.insert("pagado".into(), json!(0));
            o.insert("pagos".into(), json!([]));
        }
        _ => {}
    }
}

async fn guardia(State(e): State<Estado>, mut r: Request, siguiente: Next) -> Response {
    let ruta = r.uri().path().to_string();
    if ["/api/sesion", "/api/login", "/api/instalar"].contains(&ruta.as_str()) {
        return siguiente.run(r).await;
    }
    let Some(u) = usuario_de(&e, ficha(&r)) else {
        return fallo(StatusCode::UNAUTHORIZED, "Inicie sesion").into_response();
    };
    if !puede(&u, requiere(r.method(), &ruta)) {
        return fallo(StatusCode::FORBIDDEN, "Su rol no tiene permiso").into_response();
    }
    let filtrar = ruta.starts_with("/api/pedidos") && !puede(&u, Permiso::VerDinero);
    r.extensions_mut().insert(u);
    let respuesta = siguiente.run(r).await;
    if !filtrar {
        return respuesta;
    }
    let (mut partes, cuerpo) = respuesta.into_parts();
    let bytes = to_bytes(cuerpo, usize::MAX).await.unwrap_or_default();
    let mut v: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    ocultar_dinero(&mut v);
    partes.headers.remove(header::CONTENT_LENGTH);
    Response::from_parts(partes, Body::from(v.to_string()))
}

#[derive(Deserialize)]
struct Alta {
    #[serde(default)]
    nombre: String,
    usuario: String,
    clave: String,
    #[serde(default)]
    rol: String,
}

fn crear_usuario(c: &Connection, a: &Alta, rol: &str) -> Result<(), (StatusCode, Json<Value>)> {
    if a.nombre.trim().is_empty() || a.usuario.trim().is_empty() || a.clave.len() < 8 || rol_de(rol).is_none() {
        return Err(fallo(StatusCode::BAD_REQUEST, "Complete los datos; la clave necesita 8 caracteres o mas"));
    }
    let sal = SaltString::generate(&mut OsRng);
    let resumen = Argon2::default()
        .hash_password(a.clave.as_bytes(), &sal)
        .map_err(|_| fallo(StatusCode::INTERNAL_SERVER_ERROR, "Error interno"))?
        .to_string();
    c.execute(
        "INSERT INTO usuarios (nombre, usuario, clave, rol) VALUES (?1, ?2, ?3, ?4)",
        params![a.nombre.trim(), a.usuario.trim().to_lowercase(), resumen, rol],
    )
    .map_err(|_| rechazado("Ese usuario ya existe"))?;
    Ok(())
}

fn hay_usuarios(c: &Connection) -> rusqlite::Result<bool> {
    c.query_row("SELECT EXISTS(SELECT 1 FROM usuarios)", [], |r| r.get(0))
}

async fn sesion(State(e): State<Estado>, r: Request) -> Resultado {
    let u = usuario_de(&e, ficha(&r));
    let d = e.lock().unwrap();
    Ok(Json(json!({
        "instalar": !hay_usuarios(&d.base).map_err(interno)?,
        "usuario": u.map(|u| permisos(&u))
    })))
}

async fn instalar(State(e): State<Estado>, Json(a): Json<Alta>) -> Resultado {
    let d = e.lock().unwrap();
    if hay_usuarios(&d.base).map_err(interno)? {
        return Err(rechazado("La aplicacion ya tiene administradora"));
    }
    crear_usuario(&d.base, &a, "administradora")?;
    Ok(Json(json!({ "ok": true })))
}

async fn login(State(e): State<Estado>, Json(a): Json<Alta>) -> Result<Response, (StatusCode, Json<Value>)> {
    let mut d = e.lock().unwrap();
    let fila: Option<(i64, String, String, String)> = d
        .base
        .query_row(
            "SELECT id, nombre, rol, clave FROM usuarios WHERE usuario = ?1",
            [a.usuario.trim().to_lowercase()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()
        .map_err(interno)?;
    let mal = || fallo(StatusCode::UNAUTHORIZED, "Usuario o clave incorrectos");
    let (id, nombre, rol, resumen) = fila.ok_or_else(mal)?;
    let guardado = PasswordHash::new(&resumen).map_err(|_| mal())?;
    Argon2::default().verify_password(a.clave.as_bytes(), &guardado).map_err(|_| mal())?;
    let mut azar = [0u8; 32];
    OsRng.fill_bytes(&mut azar);
    let nueva: String = azar.iter().map(|b| format!("{b:02x}")).collect();
    let cookie = format!("sesion={nueva}; HttpOnly; SameSite=Strict; Path=/");
    d.sesiones.insert(nueva, (Usuario { id, nombre, rol }, Instant::now()));
    Ok(([(header::SET_COOKIE, cookie)], Json(json!({ "ok": true }))).into_response())
}

async fn salir(State(e): State<Estado>, r: Request) -> Resultado {
    if let Some(f) = ficha(&r) {
        e.lock().unwrap().sesiones.remove(&f);
    }
    Ok(Json(json!({ "ok": true })))
}

fn filas(c: &Connection, sql: &str, p: impl rusqlite::Params, campos: &[&str]) -> rusqlite::Result<Vec<Value>> {
    let mut s = c.prepare(sql)?;
    let lista = s
        .query_map(p, |r| {
            let mut o = serde_json::Map::new();
            for (i, nombre) in campos.iter().enumerate() {
                let v = match r.get::<_, rusqlite::types::Value>(i)? {
                    rusqlite::types::Value::Integer(n) => json!(n),
                    rusqlite::types::Value::Text(t) => json!(t),
                    _ => Value::Null,
                };
                o.insert(nombre.to_string(), v);
            }
            Ok(Value::Object(o))
        })?
        .collect();
    lista
}

async fn usuarios(State(e): State<Estado>) -> Resultado {
    let d = e.lock().unwrap();
    let l = filas(&d.base, "SELECT id, nombre, usuario, rol FROM usuarios ORDER BY nombre", [],
        &["id", "nombre", "usuario", "rol"]).map_err(interno)?;
    Ok(Json(json!(l)))
}

async fn alta(State(e): State<Estado>, Json(a): Json<Alta>) -> Resultado {
    let d = e.lock().unwrap();
    crear_usuario(&d.base, &a, &a.rol)?;
    Ok(Json(json!({ "ok": true })))
}

fn estado_pedido(c: &Connection, id: i64) -> Result<crate::nucleo::Estado, (StatusCode, Json<Value>)> {
    let texto: String = c
        .query_row("SELECT estado FROM pedidos WHERE id = ?1", [id], |r| r.get(0))
        .optional()
        .map_err(interno)?
        .ok_or_else(|| fallo(StatusCode::NOT_FOUND, "El pedido no existe"))?;
    db::estado_de(&texto).ok_or_else(|| rechazado("Estado desconocido"))
}

fn abierto(c: &Connection, id: i64) -> Result<(), (StatusCode, Json<Value>)> {
    use crate::nucleo::Estado as E;
    match estado_pedido(c, id)? {
        E::Entregado | E::Cancelado => Err(rechazado("El pedido esta cerrado")),
        _ => Ok(()),
    }
}

#[derive(Deserialize)]
struct Cita { pedido_id: i64, persona_id: i64, tipo: String, inicio: String }

async fn citas(State(e): State<Estado>) -> Resultado {
    let d = e.lock().unwrap();
    let l = filas(&d.base,
        "SELECT c.id, c.pedido_id, p.clienta, u.nombre, c.tipo, c.inicio, c.cancelada
         FROM citas c JOIN pedidos p ON p.id = c.pedido_id JOIN usuarios u ON u.id = c.persona_id
         ORDER BY c.inicio", [],
        &["id", "pedido_id", "clienta", "persona", "tipo", "inicio", "cancelada"]).map_err(interno)?;
    Ok(Json(json!(l)))
}

// R23, R24: la revision del cruce y el registro van en la misma transaccion
async fn crear_cita(State(e): State<Estado>, Json(x): Json<Cita>) -> Resultado {
    if !["cita", "prueba", "entrega"].contains(&x.tipo.as_str()) {
        return Err(fallo(StatusCode::BAD_REQUEST, "Tipo de cita no valido"));
    }
    let mut d = e.lock().unwrap();
    let tx = d.base.transaction_with_behavior(TransactionBehavior::Immediate).map_err(interno)?;
    abierto(&tx, x.pedido_id)?;
    let inicio = x.inicio.replace('T', " ");
    let minutos: Option<i64> = tx
        .query_row(
            "SELECT CASE WHEN strftime('%Y-%m-%d %H:%M', ?1) = ?1
                    THEN CAST(strftime('%s', ?1) AS INTEGER) / 60 END",
            [&inicio],
            |r| r.get(0),
        )
        .map_err(interno)?;
    let minutos = minutos.filter(|m| *m >= 0)
        .ok_or_else(|| fallo(StatusCode::BAD_REQUEST, "Fecha u hora no validas"))? as u64;
    let ocupadas: Vec<u64> = {
        let mut s = tx
            .prepare("SELECT CAST(strftime('%s', inicio) AS INTEGER) / 60 FROM citas
                      WHERE persona_id = ?1 AND cancelada = 0")
            .map_err(interno)?;
        let l = s
            .query_map([x.persona_id], |r| r.get::<_, i64>(0))
            .map_err(interno)?
            .map(|r| r.map(|n| n as u64))
            .collect::<rusqlite::Result<_>>()
            .map_err(interno)?;
        l
    };
    if !nucleo::cita_libre(&ocupadas, minutos) {
        return Err(rechazado("Esa persona ya tiene una cita en ese horario"));
    }
    tx.execute(
        "INSERT INTO citas (pedido_id, persona_id, tipo, inicio) VALUES (?1, ?2, ?3, ?4)",
        params![x.pedido_id, x.persona_id, x.tipo, inicio],
    )
    .map_err(|_| rechazado("La persona elegida no existe"))?;
    tx.commit().map_err(interno)?;
    Ok(Json(json!({ "ok": true })))
}

async fn cancelar_cita(State(e): State<Estado>, Path(id): Path<i64>) -> Resultado {
    let d = e.lock().unwrap();
    d.base.execute("UPDATE citas SET cancelada = 1 WHERE id = ?1", [id]).map_err(interno)?;
    Ok(Json(json!({ "ok": true })))
}

async fn taller(State(e): State<Estado>, Path(id): Path<i64>) -> Resultado {
    let d = e.lock().unwrap();
    estado_pedido(&d.base, id)?;
    let costurera: Option<i64> = d.base
        .query_row("SELECT usuario_id FROM asignaciones WHERE pedido_id = ?1", [id], |r| r.get(0))
        .optional()
        .map_err(interno)?;
    let notas = filas(&d.base,
        "SELECT id, tipo, texto, autora, fecha FROM notas WHERE pedido_id = ?1 ORDER BY id DESC", [id],
        &["id", "tipo", "texto", "autora", "fecha"]).map_err(interno)?;
    Ok(Json(json!({ "costurera": costurera, "notas": notas })))
}

#[derive(Deserialize)]
struct Asignacion { usuario_id: i64 }

async fn asignar(State(e): State<Estado>, Path(id): Path<i64>, Json(a): Json<Asignacion>) -> Resultado {
    let d = e.lock().unwrap();
    abierto(&d.base, id)?;
    let es: bool = d.base
        .query_row("SELECT EXISTS(SELECT 1 FROM usuarios WHERE id = ?1 AND rol = 'costurera')",
            [a.usuario_id], |r| r.get(0))
        .map_err(interno)?;
    if !es {
        return Err(rechazado("Elija una costurera"));
    }
    d.base.execute("INSERT OR REPLACE INTO asignaciones (pedido_id, usuario_id) VALUES (?1, ?2)",
        params![id, a.usuario_id]).map_err(interno)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct Nota { tipo: String, texto: String }

async fn anotar(State(e): State<Estado>, Path(id): Path<i64>, Extension(u): Extension<Usuario>, Json(n): Json<Nota>) -> Resultado {
    if !["avance", "incidencia"].contains(&n.tipo.as_str()) || n.texto.trim().is_empty() {
        return Err(fallo(StatusCode::BAD_REQUEST, "Nota no valida"));
    }
    let d = e.lock().unwrap();
    abierto(&d.base, id)?;
    d.base.execute(
        "INSERT INTO notas (pedido_id, tipo, texto, autora, fecha)
         VALUES (?1, ?2, ?3, ?4, datetime('now', '-5 hours'))",
        params![id, n.tipo, n.texto.trim(), u.nombre]).map_err(interno)?;
    Ok(Json(json!({ "ok": true })))
}

// R27: solo llega aqui quien tiene VerReportes
async fn reportes(State(e): State<Estado>) -> Resultado {
    let d = e.lock().unwrap();
    let uno = |sql: &str| d.base.query_row(sql, [], |r| r.get::<_, i64>(0)).map_err(interno);
    let cobrado = uno("SELECT COALESCE(SUM(pagado), 0) FROM pedidos WHERE estado <> 'Cancelado'")?;
    let por_cobrar = uno("SELECT COALESCE(SUM(total - pagado), 0) FROM pedidos WHERE estado <> 'Cancelado'")?;
    let retenido = uno("SELECT COALESCE(SUM(pagado), 0) FROM pedidos WHERE estado = 'Cancelado'")?;
    let estados = filas(&d.base, "SELECT estado, COUNT(*) FROM pedidos GROUP BY estado", [],
        &["estado", "cantidad"]).map_err(interno)?;
    let meses = filas(&d.base,
        "SELECT substr(fecha, 1, 7), SUM(centimos) FROM pagos WHERE anulado = 0 GROUP BY 1 ORDER BY 1 DESC", [],
        &["mes", "centimos"]).map_err(interno)?;
    Ok(Json(json!({
        "cobrado": cobrado, "por_cobrar": por_cobrar, "de_cancelados": retenido,
        "estados": estados, "meses": meses
    })))
}

pub fn app(ruta: &str) -> rusqlite::Result<Router> {
    let negocio = api::rutas(db::abrir(ruta)?);
    let base = db::abrir(ruta)?;
    base.execute_batch(
        "PRAGMA foreign_keys = ON;
        CREATE TABLE IF NOT EXISTS usuarios (
            id INTEGER PRIMARY KEY AUTOINCREMENT, nombre TEXT NOT NULL,
            usuario TEXT NOT NULL UNIQUE, clave TEXT NOT NULL, rol TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS citas (
            id INTEGER PRIMARY KEY AUTOINCREMENT, pedido_id INTEGER NOT NULL REFERENCES pedidos(id),
            persona_id INTEGER NOT NULL REFERENCES usuarios(id), tipo TEXT NOT NULL,
            inicio TEXT NOT NULL, cancelada INTEGER NOT NULL DEFAULT 0);
        CREATE TABLE IF NOT EXISTS asignaciones (pedido_id INTEGER PRIMARY KEY, usuario_id INTEGER NOT NULL);
        CREATE TABLE IF NOT EXISTS notas (
            id INTEGER PRIMARY KEY AUTOINCREMENT, pedido_id INTEGER NOT NULL, tipo TEXT NOT NULL,
            texto TEXT NOT NULL, autora TEXT NOT NULL, fecha TEXT NOT NULL);",
    )?;
    let estado: Estado = Arc::new(Mutex::new(Datos { base, sesiones: HashMap::new() }));
    let equipo = Router::new()
        .route("/api/sesion", get(sesion))
        .route("/api/instalar", post(instalar))
        .route("/api/login", post(login))
        .route("/api/salir", post(salir))
        .route("/api/usuarios", get(usuarios).post(alta))
        .route("/api/citas", get(citas).post(crear_cita))
        .route("/api/citas/{id}/cancelar", post(cancelar_cita))
        .route("/api/pedidos/{id}/taller", get(taller))
        .route("/api/pedidos/{id}/costurera", post(asignar))
        .route("/api/pedidos/{id}/notas", post(anotar))
        .route("/api/reportes", get(reportes))
        .with_state(estado.clone());
    Ok(negocio.merge(equipo).layer(from_fn_with_state(estado, guardia)))
}
