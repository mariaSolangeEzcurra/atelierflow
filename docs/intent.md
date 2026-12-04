# AtelierFlow - Intención (PDD, etapa 1)

## Objetivo
Controlar el recorrido de un vestido: pedido, pagos, confección y entrega.

## Estados del pedido
Solicitado -> Diseño -> Medidas -> Presupuesto -> Confección -> Pruebas -> Terminado -> Entregado
Pruebas -> Confección (ajustes)
Cualquier estado antes de Entregado -> Cancelado

## Requisitos
- R1: Los estados solo avanzan por las transiciones indicadas arriba.
- R2: La confección empieza solo con al menos el 50 % del total pagado.
- R3: Un pedido nunca se entrega con deuda.
- R4: Un pago se acepta solo si es mayor que 0 y no supera el saldo.
- R5: Un pedido en Pruebas puede volver a Confección.
- R6: Se puede cancelar en cualquier momento antes de la entrega.
- R7: Un pedido Entregado o Cancelado ya no cambia de estado.
- R8: Todo pedido nuevo tiene fecha de entrega. Está atrasado desde el día siguiente a esa fecha; está por vencer si faltan 7 días o menos. Los pedidos Entregados o Cancelados no cuentan. Los pedidos anteriores a R8 quedan sin fecha.
- R9: Cada pago queda en el historial con fecha y monto.
- R10: Un pago se anula una sola vez y queda registrado como anulado.
- R11: No se anula en pedidos Entregados o Cancelados.
- R12: Desde Confeccion no se anula si quedaria menos del 50 % pagado.
- R13: Cada cambio de medidas crea una version nueva; no se editan ni borran.
- R14: Lo reservado nunca supera el stock.
- R15: Solo se reserva lo disponible.
- R16: Solo se consume o libera lo reservado.
- R17: Al cancelar un pedido se libera lo que tenga reservado.
- R18: Aviso de stock bajo cuando lo disponible llega al minimo.
- R19: Catalogo de modelos con nombre, tipo, tela y enlace de foto.
- S6: Cantidades enteras (centimetros o unidades).
- S7: Solo se mueve material en pedidos abiertos.
- S8: Al entregar, lo reservado sin consumir vuelve al stock.
- S9: La foto es un enlace.
- R20: Las medidas solo se registran en Medidas, Presupuesto y Pruebas.
- R21: Un pedido Terminado y pagado por completo solo se puede entregar.
- R22: Un pedido Entregado o Cancelado es de solo lectura.
- Cambios: R6 (no se cancela si esta Terminado y pagado), R11 (no se anula en Terminado),
  R13 (medidas limitadas por R20) y S7 (no se mueve material en Terminado).
- R23: Las citas duran 60 minutos y una persona no tiene dos cruzadas.
- R24: Una cita cancelada libera el horario.
- R25: La administradora puede todo; la asesora todo salvo reportes y cuentas.
- R26: La costurera consulta, registra medidas, mueve material y anota avances; no ve montos.
- R27: Reportes solo para la administradora.
(R23 a R27: propuestas por el agente, pendientes de revision de la autora.)

## Decisiones de la autora
| Pregunta | Decisión |
|---|---|
| Adelanto para confeccionar | Al menos 50 % |
| Entregar con deuda | Nunca |
| Pago mayor que el saldo | Se rechaza |
| Volver de Pruebas a Confección | Sí |
| Límite para cancelar | Antes de la entrega |

## Supuestos (por aprobar)
- S1: Los montos se guardan en céntimos (enteros).
- S2: Solo se aceptan pagos desde el estado Presupuesto, con total mayor que 0.
- S3: Un pedido Cancelado no acepta pagos.
- S4: Un pedido Entregado no vuelve a modificarse.
- S5: El total solo se fija en Presupuesto y sin pagos registrados (aprobado).

## Fuera de alcance en esta etapa
Devoluciones de dinero, inventario, citas, medidas y roles.
