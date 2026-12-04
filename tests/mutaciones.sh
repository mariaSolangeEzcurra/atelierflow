#!/usr/bin/env bash
V=${V:-$HOME/verus/verus-x86-linux/verus}
R=${R:-/workspaces/atelierflow}

mutar() {  # nombre, edicion del codigo, edicion de la especificacion (opcional)
  T=$(mktemp -d); cp -r $R/core $R/spec $T/
  sed -i "$2" $T/core/pedido.rs
  [ -n "$3" ] && sed -i "$3" $T/spec/pedido_spec.rs
  if cmp -s $R/core/pedido.rs $T/core/pedido.rs; then
    echo "$1: NO SE APLICO"; return
  fi
  OUT=$($V $T/core/pedido.rs 2>&1)
  if echo "$OUT" | grep -qE "verified, [1-9][0-9]* errors"; then
    echo "$1: RECHAZADO (correcto)"
  elif echo "$OUT" | grep -q "verified, 0 errors"; then
    echo "$1: SOBREVIVIO (regla debil)"
  else
    echo "$1: NO COMPILO (revisar)"
  fi
}

mutar "M1 impide entregar"      's/(Estado::Terminado, Estado::Entregado) => true/(Estado::Terminado, Estado::Entregado) => false/'
mutar "M2 no cambia el estado"  's/Some(Pedido { estado: b,/Some(Pedido { estado: p.estado,/'
mutar "M3 entrega con deuda"    's/Estado::Entregado => p.pagado == p.total,/Estado::Entregado => true,/'
mutar "M4 acepta sobrepago"     's/monto <= p.total - p.pagado/monto <= p.total/'
mutar "M5 no suma el pago"      's/pagado: p.pagado + monto }/pagado: p.pagado }/'
mutar "M6 cambia presupuesto con pagos" 's/p.pagado == 0 \&\& total > 0/total > 0/'
mutar "M7 no guarda el total"   's/total: total,/total: p.total,/'
mutar "M8 se borra R3 en codigo y regla" 's/Estado::Entregado => p.pagado == p.total,/Estado::Entregado => true,/' '/b == Estado::Entregado ==> p.pagado == p.total/d'
mutar "M9 atraso desde el mismo dia" 's/hoy > entrega;/hoy >= entrega;/'
mutar "M10 aviso con 8 dias"           's/entrega - hoy <= 7;/entrega - hoy <= 8;/'
mutar "M11 cerrados cuentan atraso"    's/Estado::Entregado | Estado::Cancelado => false/Estado::Cancelado => false/'
mutar "M12 anular sin respetar el 50%" 's/resto >= p.total || resto >= p.total - resto,/true,/'
mutar "M13 anular en pedidos cerrados"  's/Estado::Cancelado | Estado::Entregado => false/Estado::Cancelado => false/'
mutar "M14 anular no descuenta"         's/pagado: resto }/pagado: p.pagado }/'
mutar "M15 ingreso no suma"            's/stock: m.stock + n,/stock: m.stock,/'
mutar "M16 reserva mas de lo libre"    's/n <= m.stock - m.reservado/n <= m.stock/'
mutar "M17 consumo no descuenta stock" 's/stock: m.stock - n,/stock: m.stock,/'
mutar "M18 liberar no libera"          's/reservado: m.reservado - n, stock: m.stock/reservado: m.reservado, stock: m.stock/'
mutar "M19 cancelar un pedido pagado"   's/Estado::Terminado => p.pagado != p.total,/Estado::Terminado => true,/'
mutar "M20 anular en Terminado"         's/Estado::Terminado | Estado::Cancelado | Estado::Entregado => false/Estado::Cancelado | Estado::Entregado => false/'
mutar "M21 medidas durante Confeccion"  's/Estado::Medidas | Estado::Presupuesto | Estado::Pruebas => true/Estado::Medidas | Estado::Presupuesto | Estado::Pruebas | Estado::Confeccion => true/'
mutar "M22 material en Terminado"       's/Estado::Cancelado | Estado::Terminado | Estado::Entregado => false/Estado::Cancelado | Estado::Entregado => false/'
mutar "M23 permite citas cruzadas"      's/if distancia < 60 {/if distancia < 30 {/'
mutar "M24 asesora ve reportes"         's/Permiso::VerReportes | Permiso::GestionarUsuarios => false/Permiso::GestionarUsuarios => false/'
mutar "M25 costurera ve dinero"         's/Permiso::Avances => true,/Permiso::Avances | Permiso::VerDinero => true,/'
