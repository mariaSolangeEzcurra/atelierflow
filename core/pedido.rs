#[path = "../spec/pedido_spec.rs"]
mod pedido_spec;
pub use pedido_spec::*;
use vstd::prelude::*;

verus! {

pub fn avanzar(p: Pedido, b: Estado) -> (r: Option<Pedido>)
    ensures
        r.is_some() <==> cambio_permitido(p, b),
        r.is_some() ==> r.unwrap().estado == b
            && r.unwrap().total == p.total && r.unwrap().pagado == p.pagado,
        pedido_valido(p) && r.is_some() ==> pedido_valido(r.unwrap()),
{
    let paso = match (p.estado, b) {
        (Estado::Solicitado, Estado::Diseno) => true,
        (Estado::Diseno, Estado::Medidas) => true,
        (Estado::Medidas, Estado::Presupuesto) => true,
        (Estado::Presupuesto, Estado::Confeccion) => true,
        (Estado::Confeccion, Estado::Pruebas) => true,
        (Estado::Pruebas, Estado::Confeccion) => true,
        (Estado::Pruebas, Estado::Terminado) => true,
        (Estado::Terminado, Estado::Entregado) => true,
        (Estado::Entregado, Estado::Cancelado) => false,
        (Estado::Cancelado, Estado::Cancelado) => false,
        (_, Estado::Cancelado) => true,
        _ => false,
    };
    let dinero = match b {
        Estado::Confeccion =>
            p.total > 0 && (p.pagado >= p.total || p.pagado >= p.total - p.pagado),
        Estado::Entregado => p.pagado == p.total,
        Estado::Cancelado => match p.estado {
            Estado::Terminado => p.pagado != p.total,
            _ => true,
        },
        _ => true,
    };
    if paso && dinero {
        Some(Pedido { estado: b, total: p.total, pagado: p.pagado })
    } else {
        None
    }
}

pub fn pagar(p: Pedido, monto: u64) -> (r: Option<Pedido>)
    ensures
        r.is_some() <==> pago_permitido(p, monto),
        r.is_some() ==> r.unwrap().pagado == p.pagado + monto
            && r.unwrap().total == p.total && r.unwrap().estado == p.estado,
        pedido_valido(p) && r.is_some() ==> pedido_valido(r.unwrap()),
{
    let estado_ok = match p.estado {
        Estado::Presupuesto | Estado::Confeccion
        | Estado::Pruebas | Estado::Terminado => true,
        _ => false,
    };
    if estado_ok && p.total > 0 && monto > 0
        && p.pagado <= p.total && monto <= p.total - p.pagado {
        Some(Pedido { estado: p.estado, total: p.total, pagado: p.pagado + monto })
    } else {
        None
    }
}

pub fn presupuestar(p: Pedido, total: u64) -> (r: Option<Pedido>)
    ensures
        r.is_some() <==> presupuesto_permitido(p, total),
        r.is_some() ==> r.unwrap().total == total
            && r.unwrap().pagado == p.pagado && r.unwrap().estado == p.estado,
        pedido_valido(p) && r.is_some() ==> pedido_valido(r.unwrap()),
{
    let en_presupuesto = match p.estado {
        Estado::Presupuesto => true,
        _ => false,
    };
    if en_presupuesto && p.pagado == 0 && total > 0 {
        Some(Pedido { estado: p.estado, total: total, pagado: p.pagado })
    } else {
        None
    }
}

// R8: devuelve (atrasado, por vencer)
pub fn plazo(e: Estado, hoy: u32, entrega: u32) -> (r: (bool, bool))
    ensures
        r.0 == atrasado(e, hoy, entrega),
        r.1 == por_vencer(e, hoy, entrega),
{
    let esta_abierto = match e {
        Estado::Entregado | Estado::Cancelado => false,
        _ => true,
    };
    let tarde = esta_abierto && hoy > entrega;
    let pronto = esta_abierto && hoy <= entrega && entrega - hoy <= 7;
    (tarde, pronto)
}

// R11, R12
pub fn anular(p: Pedido, monto: u64) -> (r: Option<Pedido>)
    ensures
        r.is_some() <==> anulacion_permitida(p, monto),
        r.is_some() ==> r.unwrap().pagado == p.pagado - monto
            && r.unwrap().total == p.total && r.unwrap().estado == p.estado,
        pedido_valido(p) && r.is_some() ==> pedido_valido(r.unwrap()),
{
    let anulable = match p.estado {
        Estado::Terminado | Estado::Cancelado | Estado::Entregado => false,
        _ => true,
    };
    if !(anulable && monto > 0 && monto <= p.pagado) {
        return None;
    }
    let resto = p.pagado - monto;
    let mitad = match p.estado {
        Estado::Confeccion | Estado::Pruebas | Estado::Terminado =>
            resto >= p.total || resto >= p.total - resto,
        _ => true,
    };
    if mitad {
        Some(Pedido { estado: p.estado, total: p.total, pagado: resto })
    } else {
        None
    }
}

// R14 a R16
pub fn ingresar(m: Material, n: u64) -> (r: Option<Material>)
    ensures
        r.is_some() <==> ingreso_permitido(m, n),
        r.is_some() ==> r.unwrap().stock == m.stock + n && r.unwrap().reservado == m.reservado,
        material_valido(m) && r.is_some() ==> material_valido(r.unwrap()),
{
    if n > 0 && m.stock <= u64::MAX - n {
        Some(Material { stock: m.stock + n, reservado: m.reservado })
    } else {
        None
    }
}

pub fn reservar(m: Material, n: u64) -> (r: Option<Material>)
    ensures
        r.is_some() <==> reserva_permitida(m, n),
        r.is_some() ==> r.unwrap().reservado == m.reservado + n && r.unwrap().stock == m.stock,
        material_valido(m) && r.is_some() ==> material_valido(r.unwrap()),
{
    if n > 0 && m.reservado <= m.stock && n <= m.stock - m.reservado {
        Some(Material { stock: m.stock, reservado: m.reservado + n })
    } else {
        None
    }
}

pub fn consumir(m: Material, n: u64) -> (r: Option<Material>)
    ensures
        r.is_some() <==> consumo_permitido(m, n),
        r.is_some() ==> r.unwrap().stock == m.stock - n && r.unwrap().reservado == m.reservado - n,
        material_valido(m) && r.is_some() ==> material_valido(r.unwrap()),
{
    if n > 0 && n <= m.reservado && n <= m.stock {
        Some(Material { stock: m.stock - n, reservado: m.reservado - n })
    } else {
        None
    }
}

pub fn liberar(m: Material, n: u64) -> (r: Option<Material>)
    ensures
        r.is_some() <==> liberacion_permitida(m, n),
        r.is_some() ==> r.unwrap().reservado == m.reservado - n && r.unwrap().stock == m.stock,
        material_valido(m) && r.is_some() ==> material_valido(r.unwrap()),
{
    if n > 0 && n <= m.reservado {
        Some(Material { reservado: m.reservado - n, stock: m.stock })
    } else {
        None
    }
}

// R20
pub fn permite_medidas(p: Pedido) -> (r: bool)
    ensures r == medidas_permitidas(p),
{
    match p.estado {
        Estado::Medidas | Estado::Presupuesto | Estado::Pruebas => true,
        _ => false,
    }
}

// R21, R22
pub fn permite_material(e: Estado) -> (r: bool)
    ensures r == material_permitido(e),
{
    match e {
        Estado::Cancelado | Estado::Terminado | Estado::Entregado => false,
        _ => true,
    }
}

// R23: verdadero solo si la nueva cita no se cruza con ninguna
pub fn cita_libre(ocupadas: &Vec<u64>, inicio: u64) -> (r: bool)
    ensures
        r == (forall|i: int| 0 <= i < ocupadas@.len() ==> !cruza(#[trigger] ocupadas@[i], inicio)),
{
    let mut k: usize = 0;
    while k < ocupadas.len()
        invariant
            k <= ocupadas@.len(),
            forall|i: int| 0 <= i < k ==> !cruza(#[trigger] ocupadas@[i], inicio),
        decreases ocupadas@.len() - k,
    {
        let a = ocupadas[k];
        let distancia = if a >= inicio { a - inicio } else { inicio - a };
        if distancia < 60 {
            assert(cruza(ocupadas@[k as int], inicio));
            return false;
        }
        k = k + 1;
    }
    true
}

// R25, R26
pub fn autorizado(r: Rol, a: Permiso) -> (ok: bool)
    ensures ok == permitido(r, a),
{
    match r {
        Rol::Administradora => true,
        Rol::Asesora => match a {
            Permiso::VerReportes | Permiso::GestionarUsuarios => false,
            _ => true,
        },
        Rol::Costurera => match a {
            Permiso::Consultar | Permiso::Medidas | Permiso::Materiales | Permiso::Avances => true,
            _ => false,
        },
    }
}

fn main() {}

}
