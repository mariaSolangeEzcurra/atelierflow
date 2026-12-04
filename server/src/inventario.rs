//! Capa no verificada: guarda materiales y modelos. Las cantidades las decide el nucleo.
use crate::db::{estado_de, Fallo};
use crate::nucleo::{self, Estado, Material};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};

pub fn crear_tablas(c: &Connection) -> rusqlite::Result<()> {
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS materiales (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            nombre TEXT NOT NULL, unidad TEXT NOT NULL,
            stock INTEGER NOT NULL CHECK (stock >= 0),
            reservado INTEGER NOT NULL CHECK (reservado >= 0 AND reservado <= stock),
            minimo INTEGER NOT NULL CHECK (minimo >= 0)
        );
        CREATE TABLE IF NOT EXISTS reservas (
            pedido_id INTEGER NOT NULL, material_id INTEGER NOT NULL,
            cantidad INTEGER NOT NULL CHECK (cantidad >= 0),
            PRIMARY KEY (pedido_id, material_id)
        );
        CREATE TABLE IF NOT EXISTS modelos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            nombre TEXT NOT NULL, tipo TEXT NOT NULL, tela TEXT NOT NULL, foto TEXT NOT NULL
        );",
    )
}

#[derive(Serialize)]
pub struct Reserva { pub pedido_id: i64, pub cantidad: u64 }

#[derive(Serialize)]
pub struct Existencia {
    pub id: i64,
    pub nombre: String,
    pub unidad: String,
    pub stock: u64,
    pub reservado: u64,
    pub minimo: u64,
    pub bajo: bool,
    pub reservas: Vec<Reserva>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Accion { Reservar, Consumir, Liberar }

pub fn leer(c: &Connection, id: i64) -> rusqlite::Result<Existencia> {
    let mut m = c.query_row(
        "SELECT id, nombre, unidad, stock, reservado, minimo FROM materiales WHERE id = ?1",
        [id],
        |r| {
            let stock = r.get::<_, i64>(3)? as u64;
            let reservado = r.get::<_, i64>(4)? as u64;
            let minimo = r.get::<_, i64>(5)? as u64;
            Ok(Existencia {
                id: r.get(0)?, nombre: r.get(1)?, unidad: r.get(2)?,
                stock, reservado, minimo,
                bajo: stock.saturating_sub(reservado) <= minimo, // R18
                reservas: Vec::new(),
            })
        },
    )?;
    let mut s = c.prepare("SELECT pedido_id, cantidad FROM reservas WHERE material_id = ?1 AND cantidad > 0")?;
    m.reservas = s
        .query_map([id], |r| Ok(Reserva { pedido_id: r.get(0)?, cantidad: r.get::<_, i64>(1)? as u64 }))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(m)
}

pub fn listar(c: &Connection) -> rusqlite::Result<Vec<Existencia>> {
    let mut s = c.prepare("SELECT id FROM materiales ORDER BY nombre")?;
    let ids = s.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<Vec<i64>>>()?;
    ids.into_iter().map(|id| leer(c, id)).collect()
}

pub fn crear(c: &Connection, nombre: &str, unidad: &str, minimo: u64) -> rusqlite::Result<Existencia> {
    c.execute(
        "INSERT INTO materiales (nombre, unidad, stock, reservado, minimo) VALUES (?1, ?2, 0, 0, ?3)",
        params![nombre, unidad, minimo as i64],
    )?;
    leer(c, c.last_insert_rowid())
}

fn guardar(c: &Connection, id: i64, m: Material) -> rusqlite::Result<usize> {
    c.execute(
        "UPDATE materiales SET stock = ?1, reservado = ?2 WHERE id = ?3",
        params![m.stock as i64, m.reservado as i64, id],
    )
}

pub fn ingresar(c: &mut Connection, id: i64, n: u64) -> Result<Existencia, Fallo> {
    let tx = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let e = leer(&tx, id)?;
    let nuevo = nucleo::ingresar(Material { stock: e.stock, reservado: e.reservado }, n)
        .ok_or(Fallo::Rechazado)?;
    guardar(&tx, id, nuevo)?;
    let fila = leer(&tx, id)?;
    tx.commit()?;
    Ok(fila)
}

pub fn mover(c: &mut Connection, id: i64, pedido: i64, accion: Accion, n: u64) -> Result<Existencia, Fallo> {
    let tx = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let e = leer(&tx, id)?;
    let estado: String = tx.query_row("SELECT estado FROM pedidos WHERE id = ?1", [pedido], |r| r.get(0))?;
    // S7: solo pedidos abiertos
    if matches!(estado_de(&estado), None | Some(Estado::Entregado) | Some(Estado::Cancelado)) {
        return Err(Fallo::Rechazado);
    }
    let del_pedido = tx
        .query_row(
            "SELECT cantidad FROM reservas WHERE pedido_id = ?1 AND material_id = ?2",
            params![pedido, id],
            |r| r.get::<_, i64>(0),
        )
        .optional()?
        .unwrap_or(0) as u64;
    // un pedido solo consume o libera lo que el mismo reservo
    if !matches!(accion, Accion::Reservar) && n > del_pedido {
        return Err(Fallo::Rechazado);
    }
    let actual = Material { stock: e.stock, reservado: e.reservado };
    let nuevo = match accion {
        Accion::Reservar => nucleo::reservar(actual, n),
        Accion::Consumir => nucleo::consumir(actual, n),
        Accion::Liberar => nucleo::liberar(actual, n),
    }
    .ok_or(Fallo::Rechazado)?;
    let queda = match accion {
        Accion::Reservar => del_pedido + n,
        _ => del_pedido - n,
    };
    guardar(&tx, id, nuevo)?;
    tx.execute(
        "INSERT OR REPLACE INTO reservas (pedido_id, material_id, cantidad) VALUES (?1, ?2, ?3)",
        params![pedido, id, queda as i64],
    )?;
    let fila = leer(&tx, id)?;
    tx.commit()?;
    Ok(fila)
}

// R17 y S8: al cerrar un pedido, lo reservado vuelve a estar disponible
pub fn liberar_pedido(c: &Connection, pedido: i64) -> Result<(), Fallo> {
    let mut s = c.prepare("SELECT material_id, cantidad FROM reservas WHERE pedido_id = ?1 AND cantidad > 0")?;
    let lista = s
        .query_map([pedido], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)? as u64)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (id, n) in lista {
        let e = leer(c, id)?;
        let nuevo = nucleo::liberar(Material { stock: e.stock, reservado: e.reservado }, n)
            .ok_or(Fallo::Rechazado)?;
        guardar(c, id, nuevo)?;
    }
    c.execute("DELETE FROM reservas WHERE pedido_id = ?1", [pedido])?;
    Ok(())
}

#[derive(Serialize, Deserialize)]
pub struct Modelo {
    #[serde(default)]
    pub id: i64,
    pub nombre: String,
    pub tipo: String,
    pub tela: String,
    #[serde(default)]
    pub foto: String,
}

pub fn modelos(c: &Connection) -> rusqlite::Result<Vec<Modelo>> {
    let mut s = c.prepare("SELECT id, nombre, tipo, tela, foto FROM modelos ORDER BY id DESC")?;
    let filas = s
        .query_map([], |r| Ok(Modelo {
            id: r.get(0)?, nombre: r.get(1)?, tipo: r.get(2)?, tela: r.get(3)?, foto: r.get(4)?,
        }))?
        .collect();
    filas
}

pub fn crear_modelo(c: &Connection, m: &Modelo) -> rusqlite::Result<()> {
    c.execute(
        "INSERT INTO modelos (nombre, tipo, tela, foto) VALUES (?1, ?2, ?3, ?4)",
        params![m.nombre.trim(), m.tipo.trim(), m.tela.trim(), m.foto.trim()],
    )?;
    Ok(())
}
