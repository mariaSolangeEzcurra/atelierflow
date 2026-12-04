use vstd::prelude::*;

verus! {

#[derive(Clone, Copy)]
pub enum Estado {
    Solicitado, Diseno, Medidas, Presupuesto,
    Confeccion, Pruebas, Terminado, Entregado, Cancelado,
}

#[derive(Clone, Copy)]
pub struct Pedido { pub estado: Estado, pub total: u64, pub pagado: u64 }

// R1, R5, R6, R7: transiciones permitidas
pub open spec fn transicion(a: Estado, b: Estado) -> bool {
    ||| a == Estado::Solicitado && b == Estado::Diseno
    ||| a == Estado::Diseno && b == Estado::Medidas
    ||| a == Estado::Medidas && b == Estado::Presupuesto
    ||| a == Estado::Presupuesto && b == Estado::Confeccion
    ||| a == Estado::Confeccion && b == Estado::Pruebas
    ||| a == Estado::Pruebas && b == Estado::Confeccion
    ||| a == Estado::Pruebas && b == Estado::Terminado
    ||| a == Estado::Terminado && b == Estado::Entregado
    ||| b == Estado::Cancelado && a != Estado::Entregado && a != Estado::Cancelado
}

// R2 y R3: condiciones de dinero para cambiar de estado
pub open spec fn cambio_permitido(p: Pedido, b: Estado) -> bool {
    &&& transicion(p.estado, b)
    &&& b == Estado::Confeccion ==> p.total > 0 && 2 * p.pagado >= p.total
    &&& b == Estado::Entregado ==> p.pagado == p.total
    // R21: terminado y pagado solo se puede entregar
    &&& b == Estado::Cancelado ==> !(p.estado == Estado::Terminado && p.pagado == p.total)
}

// R4, S2, S3, S4: cuando se acepta un pago
pub open spec fn pago_permitido(p: Pedido, monto: u64) -> bool {
    &&& p.estado != Estado::Solicitado && p.estado != Estado::Diseno
    &&& p.estado != Estado::Medidas
    &&& p.estado != Estado::Entregado && p.estado != Estado::Cancelado
    &&& p.total > 0
    &&& monto > 0
    &&& p.pagado + monto <= p.total
}

// S5: cuando se puede fijar el presupuesto
pub open spec fn presupuesto_permitido(p: Pedido, total: u64) -> bool {
    &&& p.estado == Estado::Presupuesto
    &&& p.pagado == 0
    &&& total > 0
}

// Lo que SIEMPRE debe ser cierto en un pedido
pub open spec fn pedido_valido(p: Pedido) -> bool {
    &&& p.pagado <= p.total
    &&& (p.estado == Estado::Confeccion || p.estado == Estado::Pruebas
         || p.estado == Estado::Terminado || p.estado == Estado::Entregado)
        ==> p.total > 0 && 2 * p.pagado >= p.total
    &&& p.estado == Estado::Entregado ==> p.pagado == p.total
}

// R8: las fechas son numeros de dia consecutivos
pub open spec fn abierto(e: Estado) -> bool {
    e != Estado::Entregado && e != Estado::Cancelado
}

pub open spec fn atrasado(e: Estado, hoy: u32, entrega: u32) -> bool {
    abierto(e) && hoy > entrega
}

pub open spec fn por_vencer(e: Estado, hoy: u32, entrega: u32) -> bool {
    abierto(e) && hoy <= entrega && entrega - hoy <= 7
}

// R11 y R12: cuando se puede anular un pago
pub open spec fn anulacion_permitida(p: Pedido, monto: u64) -> bool {
    &&& p.estado != Estado::Entregado && p.estado != Estado::Cancelado
    &&& p.estado != Estado::Terminado
    &&& 0 < monto <= p.pagado
    &&& (p.estado == Estado::Confeccion || p.estado == Estado::Pruebas
         || p.estado == Estado::Terminado) ==> 2 * (p.pagado - monto) >= p.total
}

// R14 a R16: materiales
#[derive(Clone, Copy)]
pub struct Material { pub stock: u64, pub reservado: u64 }

pub open spec fn material_valido(m: Material) -> bool { m.reservado <= m.stock }

pub open spec fn ingreso_permitido(m: Material, n: u64) -> bool {
    n > 0 && m.stock + n <= u64::MAX
}
pub open spec fn reserva_permitida(m: Material, n: u64) -> bool {
    n > 0 && m.reservado + n <= m.stock
}
pub open spec fn consumo_permitido(m: Material, n: u64) -> bool {
    0 < n && n <= m.reservado && n <= m.stock
}
pub open spec fn liberacion_permitida(m: Material, n: u64) -> bool {
    0 < n && n <= m.reservado
}

// R20: cuando se registran medidas
pub open spec fn medidas_permitidas(p: Pedido) -> bool {
    p.estado == Estado::Medidas || p.estado == Estado::Presupuesto || p.estado == Estado::Pruebas
}

// R21, R22: cuando se mueve material para un pedido
pub open spec fn material_permitido(e: Estado) -> bool {
    e != Estado::Terminado && e != Estado::Entregado && e != Estado::Cancelado
}

// R23: citas de 60 minutos (inicio en minutos)
pub open spec fn cruza(a: u64, b: u64) -> bool { a - b < 60 && b - a < 60 }

// R25, R26: roles y permisos
#[derive(Clone, Copy)]
pub enum Rol { Administradora, Asesora, Costurera }

#[derive(Clone, Copy)]
pub enum Permiso {
    Consultar, Pedidos, VerDinero, Medidas, Materiales, Catalogo,
    Citas, Asignar, Avances, VerReportes, GestionarUsuarios,
}

pub open spec fn permitido(r: Rol, a: Permiso) -> bool {
    match r {
        Rol::Administradora => true,
        Rol::Asesora => a != Permiso::VerReportes && a != Permiso::GestionarUsuarios,
        Rol::Costurera => a == Permiso::Consultar || a == Permiso::Medidas
            || a == Permiso::Materiales || a == Permiso::Avances,
    }
}

fn main() {}

}
