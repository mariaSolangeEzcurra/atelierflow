use crate::nucleo::{self, Estado, Pedido};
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
    pub fecha_entrega: Option<String>,
    pub atrasado: bool,
    pub por_vencer: bool,
    pub pagos: Vec<Pago>,
    pub medidas: Vec<Medida>,
}

#[derive(Serialize)]
pub struct Pago {
    pub id: i64,
    pub centimos: u64,
    pub fecha: String,
    pub anulado: bool,
}

#[derive(Serialize, serde::Deserialize)]
pub struct Medida {
    #[serde(default)]
    pub fecha: String,
    pub busto: f64,
    pub cintura: f64,
    pub cadera: f64,
    pub largo: f64,
    #[serde(default)]
    pub notas: String,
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
    if c.prepare("SELECT fecha_entrega FROM pedidos LIMIT 1").is_err() {
        c.execute_batch("ALTER TABLE pedidos ADD COLUMN fecha_entrega TEXT;")?;
    }
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS pagos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            pedido_id INTEGER NOT NULL REFERENCES pedidos(id),
            centimos INTEGER NOT NULL CHECK (centimos > 0),
            fecha TEXT NOT NULL,
            anulado INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS medidas (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            pedido_id INTEGER NOT NULL REFERENCES pedidos(id),
            fecha TEXT NOT NULL,
            busto REAL NOT NULL, cintura REAL NOT NULL,
            cadera REAL NOT NULL, largo REAL NOT NULL,
            notas TEXT NOT NULL
        );",
    )?;
    crate::inventario::crear_tablas(&c)?;
    Ok(c)
}

pub fn fecha_valida(c: &Connection, fecha: &str) -> rusqlite::Result<bool> {
    c.query_row("SELECT IFNULL(date(?1) = ?1, 0)", [fecha], |r| r.get(0))
}

pub fn leer(c: &Connection, id: i64) -> rusqlite::Result<Fila> {
    let mut f = leer_pedido(c, id)?;
    let mut s = c.prepare("SELECT id, centimos, fecha, anulado FROM pagos WHERE pedido_id = ?1 ORDER BY id")?;
    f.pagos = s
        .query_map([id], |r| Ok(Pago {
            id: r.get(0)?,
            centimos: r.get::<_, i64>(1)? as u64,
            fecha: r.get(2)?,
            anulado: r.get(3)?,
        }))?
        .collect::<rusqlite::Result<_>>()?;
    let mut s = c.prepare("SELECT fecha, busto, cintura, cadera, largo, notas FROM medidas WHERE pedido_id = ?1 ORDER BY id DESC")?;
    f.medidas = s
        .query_map([id], |r| Ok(Medida {
            fecha: r.get(0)?,
            busto: r.get(1)?,
            cintura: r.get(2)?,
            cadera: r.get(3)?,
            largo: r.get(4)?,
            notas: r.get(5)?,
        }))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(f)
}

fn leer_pedido(c: &Connection, id: i64) -> rusqlite::Result<Fila> {
    // T6: la fecha de hoy (Peru) sale del reloj del sistema
    c.query_row(
        "SELECT id, clienta, telefono, vestido, estado, total, pagado, fecha_entrega,
                CAST(julianday(fecha_entrega) AS INTEGER),
                CAST(julianday(date('now', '-5 hours')) AS INTEGER)
         FROM pedidos WHERE id = ?1",
        [id],
        |r| {
            let estado: String = r.get(4)?;
            let dia: Option<u32> = r.get(8)?;
            let hoy: u32 = r.get(9)?;
            let (atrasado, por_vencer) = match (estado_de(&estado), dia) {
                (Some(e), Some(dia)) => nucleo::plazo(e, hoy, dia),
                _ => (false, false),
            };
            Ok(Fila {
                id: r.get(0)?,
                clienta: r.get(1)?,
                telefono: r.get(2)?,
                vestido: r.get(3)?,
                estado,
                total: r.get::<_, i64>(5)? as u64,
                pagado: r.get::<_, i64>(6)? as u64,
                fecha_entrega: r.get(7)?,
                atrasado,
                por_vencer,
                pagos: Vec::new(),
                medidas: Vec::new(),
            })
        },
    )
}

pub fn listar(c: &Connection) -> rusqlite::Result<Vec<Fila>> {
    let mut s = c.prepare("SELECT id FROM pedidos ORDER BY id DESC")?;
    let ids = s.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<Vec<i64>>>()?;
    ids.into_iter().map(|id| leer(c, id)).collect()
}

pub fn crear(c: &Connection, clienta: &str, telefono: &str, vestido: &str, fecha: &str) -> rusqlite::Result<Fila> {
    c.execute(
        "INSERT INTO pedidos (clienta, telefono, vestido, estado, total, pagado, fecha_entrega)
         VALUES (?1, ?2, ?3, 'Solicitado', 0, 0, ?4)",
        params![clienta, telefono, vestido, fecha],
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

fn estado_actual(f: &Fila) -> Result<Pedido, Fallo> {
    let estado = estado_de(&f.estado).ok_or(Fallo::Rechazado)?;
    Ok(Pedido { estado, total: f.total, pagado: f.pagado })
}

fn guardar(c: &Connection, id: i64, p: Pedido) -> rusqlite::Result<usize> {
    c.execute(
        "UPDATE pedidos SET estado = ?1, total = ?2, pagado = ?3 WHERE id = ?4",
        params![nombre_de(p.estado), p.total as i64, p.pagado as i64, id],
    )
}

// T2: leer, decidir y guardar en una sola transaccion
pub fn aplicar(
    c: &mut Connection,
    id: i64,
    operacion: impl FnOnce(Pedido) -> Option<Pedido>,
) -> Result<Fila, Fallo> {
    let tx = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actual = estado_actual(&leer(&tx, id)?)?;
    let nuevo = operacion(actual).ok_or(Fallo::Rechazado)?;
    guardar(&tx, id, nuevo)?;
    if matches!(nuevo.estado, Estado::Entregado | Estado::Cancelado) {
        crate::inventario::liberar_pedido(&tx, id)?;
    }
    let fila = leer(&tx, id)?;
    tx.commit()?;
    Ok(fila)
}

// R9: el pago y su registro se guardan juntos
pub fn pagar(c: &mut Connection, id: i64, centimos: u64) -> Result<Fila, Fallo> {
    let tx = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actual = estado_actual(&leer(&tx, id)?)?;
    let nuevo = nucleo::pagar(actual, centimos).ok_or(Fallo::Rechazado)?;
    guardar(&tx, id, nuevo)?;
    tx.execute(
        "INSERT INTO pagos (pedido_id, centimos, fecha) VALUES (?1, ?2, datetime('now', '-5 hours'))",
        params![id, centimos as i64],
    )?;
    let fila = leer(&tx, id)?;
    tx.commit()?;
    Ok(fila)
}

// R10, R11, R12
pub fn anular_pago(c: &mut Connection, id: i64, pago: i64) -> Result<Fila, Fallo> {
    let tx = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actual = estado_actual(&leer(&tx, id)?)?;
    let (centimos, anulado): (i64, bool) = tx.query_row(
        "SELECT centimos, anulado FROM pagos WHERE id = ?1 AND pedido_id = ?2",
        params![pago, id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if anulado {
        return Err(Fallo::Rechazado);
    }
    let nuevo = nucleo::anular(actual, centimos as u64).ok_or(Fallo::Rechazado)?;
    guardar(&tx, id, nuevo)?;
    tx.execute("UPDATE pagos SET anulado = 1 WHERE id = ?1", [pago])?;
    let fila = leer(&tx, id)?;
    tx.commit()?;
    Ok(fila)
}

// R13: solo se agregan versiones; no hay edicion ni borrado
pub fn agregar_medidas(c: &Connection, id: i64, m: &Medida) -> Result<Fila, Fallo> {
    let tx = rusqlite::Transaction::new_unchecked(c, TransactionBehavior::Immediate)?;
    if !nucleo::permite_medidas(estado_actual(&leer(&tx, id)?)?) {
        return Err(Fallo::Rechazado);
    }
    tx.execute(
        "INSERT INTO medidas (pedido_id, fecha, busto, cintura, cadera, largo, notas)
         VALUES (?1, datetime('now', '-5 hours'), ?2, ?3, ?4, ?5, ?6)",
        params![id, m.busto, m.cintura, m.cadera, m.largo, m.notas.trim()],
    )?;
    let fila = leer(&tx, id)?;
    tx.commit()?;
    Ok(fila)
}
