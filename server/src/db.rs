use crate::nucleo::{Estado, Pedido};
use rusqlite::{params, Connection, TransactionBehavior};
use serde::Serialize;

pub const NOMBRES: [&str; 9] = [
    "Solicitado", "Diseno", "Medidas", "Presupuesto", "Confeccion",
    "Pruebas", "Terminado", "Entregado", "Cancelado",
];

pub fn estado_de(s: &str) -> Option<Estado> {
    use Estado::*;
    let todos = [Solicitado, Diseno, Medidas, Presupuesto, Confeccion,
                 Pruebas, Terminado, Entregado, Cancelado];
    NOMBRES.iter().position(|n| *n == s).map(|i| todos[i])
}

pub fn nombre_de(e: Estado) -> &'static str {
    NOMBRES[e as usize]
}

#[derive(Serialize)]
pub struct Fila {
    pub id: i64,
    pub clienta: String,
    pub telefono: String,
    pub vestido: String,
    pub estado: String,
    pub total: u64,
    pub pagado: u64,
}

pub fn abrir(ruta: &str) -> rusqlite::Result<Connection> {
    let c = Connection::open(ruta)?;
    c.busy_timeout(std::time::Duration::from_secs(5))?;
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS pedidos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            clienta TEXT NOT NULL,
            telefono TEXT NOT NULL,
            vestido TEXT NOT NULL,
            estado TEXT NOT NULL,
            total INTEGER NOT NULL CHECK (total >= 0),
            pagado INTEGER NOT NULL CHECK (pagado >= 0 AND pagado <= total)
        );",
    )?;
    Ok(c)
}

pub fn leer(c: &Connection, id: i64) -> rusqlite::Result<Fila> {
    c.query_row(
        "SELECT id, clienta, telefono, vestido, estado, total, pagado
         FROM pedidos WHERE id = ?1",
        [id],
        |r| Ok(Fila {
            id: r.get(0)?,
            clienta: r.get(1)?,
            telefono: r.get(2)?,
            vestido: r.get(3)?,
            estado: r.get(4)?,
            total: r.get::<_, i64>(5)? as u64,
            pagado: r.get::<_, i64>(6)? as u64,
        }),
    )
}

pub fn listar(c: &Connection) -> rusqlite::Result<Vec<Fila>> {
    let mut s = c.prepare("SELECT id FROM pedidos ORDER BY id DESC")?;
    let ids = s.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<Vec<i64>>>()?;
    ids.into_iter().map(|id| leer(c, id)).collect()
}

pub fn crear(c: &Connection, clienta: &str, telefono: &str, vestido: &str) -> rusqlite::Result<Fila> {
    c.execute(
        "INSERT INTO pedidos (clienta, telefono, vestido, estado, total, pagado)
         VALUES (?1, ?2, ?3, 'Solicitado', 0, 0)",
        params![clienta, telefono, vestido],
    )?;
    leer(c, c.last_insert_rowid())
}

#[derive(Debug)]
pub enum Fallo {
    NoExiste,
    Rechazado,
    Base(rusqlite::Error),
}

impl From<rusqlite::Error> for Fallo {
    fn from(e: rusqlite::Error) -> Self {
        match e {
            rusqlite::Error::QueryReturnedNoRows => Fallo::NoExiste,
            otro => Fallo::Base(otro),
        }
    }
}

// T2: leer, decidir y guardar en una sola transaccion
pub fn aplicar(
    c: &mut Connection,
    id: i64,
    operacion: impl FnOnce(Pedido) -> Option<Pedido>,
) -> Result<Fila, Fallo> {
    let tx = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let f = leer(&tx, id)?;
    let estado = estado_de(&f.estado).ok_or(Fallo::Rechazado)?;
    let nuevo = operacion(Pedido { estado, total: f.total, pagado: f.pagado })
        .ok_or(Fallo::Rechazado)?;
    tx.execute(
        "UPDATE pedidos SET estado = ?1, total = ?2, pagado = ?3 WHERE id = ?4",
        params![nombre_de(nuevo.estado), nuevo.total as i64, nuevo.pagado as i64, id],
    )?;
    let guardado = leer(&tx, id)?;
    tx.commit()?;
    Ok(guardado)
}
