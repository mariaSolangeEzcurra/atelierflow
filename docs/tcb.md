# Frontera de confianza (PDD, etapa 3)

## Se demuestra con Verus
Funciones avanzar, pagar y presupuestar, y que un pedido válido siga siendo válido.

## Se confía (no se demuestra) y se prueba
| ID | Pieza | Qué suponemos | Prueba planificada |
|---|---|---|---|
| T1 | Leer pedido de SQLite | Devuelve lo que se guardó | Guardar, leer y comparar |
| T2 | Guardar pedido en SQLite | Guarda todo o nada, sin pisar otro cambio | Pagos simultáneos al mismo pedido |
| T3 | API (Axum) | Usa siempre las funciones verificadas | Peticiones válidas e inválidas |
| T4 | Interfaz (React) | Muestra el estado real | Recorrido completo con Playwright |
| T5 | Herramientas | Verus, Z3, vstd y Rust funcionan correctamente | Sin prueba propia |
| T6 | Reloj y conversion de fechas | La fecha de Peru y el numero de dia son correctos | Fechas pasadas, de hoy, futuras e invalidas |
| T7 | Claves (Argon2) y sesiones | Solo quien conoce la clave obtiene sesion | t11 |
| T8 | Permiso exigido por cada ruta y filtro de montos | La API consulta el permiso correcto | t11 |

## Fuera de la garantía
Que el dinero se haya recibido realmente, caídas del servidor, diseño visual y requisitos no escritos.
