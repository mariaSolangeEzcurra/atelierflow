# Recibo de verificacion

| Requisito | Tipo | Evidencia |
|---|---|---|
| R1 Transiciones de estado | Demostrado (Verus) | avanzar |
| R2 50 % para confeccionar | Demostrado (Verus) | avanzar |
| R3 No entregar con deuda | Demostrado (Verus) | avanzar |
| R4 Pago mayor que 0 y hasta el saldo | Demostrado (Verus) | pagar |
| R5 Volver de Pruebas a Confeccion | Demostrado (Verus) | avanzar |
| R6 Cancelar antes de la entrega | Demostrado (Verus) | avanzar |
| R7 / S4 Pedido cerrado no cambia | Demostrado (Verus) | avanzar, pagar, presupuestar |
| S1 Montos en centimos | Diseno (tipos enteros) | Pedido |
| S2, S3 Cuando se aceptan pagos | Demostrado (Verus) | pagar |
| S5 Presupuesto sin pagos previos | Demostrado (Verus) | presupuestar |
| T1 Lectura y guardado | Probado | t1 |
| T2 Pagos simultaneos | Probado | t2 |
| T3 La API usa el nucleo | Probado | t3 |
| T4 Interfaz | Probado a mano | Recorrido del caso de estudio |
| R8 Atrasado y por vencer | Demostrado (Verus) | plazo |
| T6 Fecha de hoy y conversion de fechas | Probado | t6 |
| R9, R10 Historial y anulacion unica | Probado | t2, t7 |
| R11, R12 Cuando se puede anular | Demostrado (Verus) | anular |
| R13 Versiones de medidas | Probado | t8 |
| R14, R15, R16 Reglas de stock y reserva | Demostrado (Verus) | ingresar, reservar, consumir, liberar |
| R16 por pedido, R17, S7, S8 | Probado | t9 |
| R18, R19 Stock bajo y catalogo | Probado | t9 |
| R20 Cuando se registran medidas | Demostrado (Verus) | permite_medidas |
| R21 Terminado y pagado solo se entrega | Demostrado (Verus) | avanzar, anular, permite_material |
| R22 Pedido cerrado de solo lectura | Demostrado (Verus) | avanzar, pagar, anular, permisos |
| R20 a R22 aplicadas en la API | Probado | t10 |
| R23 Citas sin cruce por persona | Demostrado (Verus) | cita_libre |
| R24 Cita cancelada libera el horario | Probado | t11 |
| R25, R26 Permisos por rol | Demostrado (Verus) | autorizado |
| R27 Reportes y montos protegidos en la API | Probado | t11 |
| T7 Claves y sesiones; T8 ruta a permiso | Probado | t11 |

Lo demostrado se refiere a las funciones del nucleo, no a la aplicacion completa.
Limitaciones: sin inicio de sesion ni roles; no hay devoluciones de dinero.
