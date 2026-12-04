# AtelierFlow
Aplicacion demostrativa del ciclo PDD (Proof-Driven Development) para un taller de vestidos.
Adaptacion del flujo de PDD Kit usando Verus y Claude como agente de codigo.

## Ejecutar (Linux / Codespaces, requiere Rust y Node.js)
    cd web && npm install && npm run build
    cd ../server && cargo run
Abrir http://localhost:3000

## Verificar
    verus core/pedido.rs
    bash tests/mutaciones.sh
    cd server && cargo test

## Documentos
- docs/intent.md: intencion y decisiones
- spec/pedido_spec.rs: especificacion
- docs/tcb.md: frontera de confianza
- docs/mutaciones.txt y docs/pruebas.txt: resultados
- docs/recibo.md: demostrado frente a probado
