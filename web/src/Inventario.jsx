import { useEffect, useState } from 'react'

async function pedir(ruta, cuerpo) {
  const r = await fetch(ruta, cuerpo && {
    method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(cuerpo)
  })
  const datos = await r.json().catch(() => ({}))
  if (!r.ok) throw new Error(datos.error || 'No se pudo completar la operación')
  return datos
}

function useLista(ruta) {
  const [lista, setLista] = useState([])
  const [error, setError] = useState('')
  const recargar = () => pedir(ruta).then(setLista).catch((e) => setError(e.message))
  useEffect(() => { recargar() }, [])
  const hacer = async (destino, cuerpo) => {
    try { await pedir(destino, cuerpo); setError(''); await recargar(); return true }
    catch (e) { setError(e.message); return false }
  }
  return { lista, error, hacer }
}

function Material({ m, abiertos, hacer }) {
  const [cantidad, setCantidad] = useState('')
  const [pedido, setPedido] = useState('')
  const n = Number(cantidad)
  const valido = Number.isInteger(n) && n > 0
  const mover = async (accion) => {
    if (await hacer(`/api/materiales/${m.id}/reserva`, { pedido_id: Number(pedido), accion, cantidad: n })) setCantidad('')
  }
  return (
    <div className="panel">
      <h3>{m.nombre} {m.bajo && <span className="mensaje-error">Stock bajo</span>}</h3>
      <p>Stock {m.stock} · Reservado {m.reservado} · <strong>Disponible {m.stock - m.reservado}</strong> {m.unidad}</p>
      {m.reservas.map((r) => <small key={r.pedido_id}>Pedido #{r.pedido_id}: {r.cantidad} reservado. </small>)}
      <div className="form-pago" style={{ flexWrap: 'wrap' }}>
        <input type="number" min="1" step="1" placeholder="Cantidad" aria-label="Cantidad"
          value={cantidad} onChange={(e) => setCantidad(e.target.value)} />
        <button className="boton-pequeno" disabled={!valido}
          onClick={async () => (await hacer(`/api/materiales/${m.id}/ingresar`, { cantidad: n })) && setCantidad('')}>
          Ingresar
        </button>
        <select aria-label="Pedido" value={pedido} onChange={(e) => setPedido(e.target.value)}>
          <option value="">Elegir pedido</option>
          {abiertos.map((p) => <option key={p.id} value={p.id}>#{p.id} {p.clienta}</option>)}
        </select>
        {['reservar', 'consumir', 'liberar'].map((a) => (
          <button key={a} className="boton-pequeno" disabled={!valido || !pedido} onClick={() => mover(a)}>{a}</button>
        ))}
      </div>
    </div>
  )
}

export function Inventario({ pedidos }) {
  const { lista, error, hacer } = useLista('/api/materiales')
  const vacio = { nombre: '', unidad: 'cm', minimo: '' }
  const [d, setD] = useState(vacio)
  const abiertos = pedidos.filter((p) => !['Entregado', 'Cancelado'].includes(p.estado))
  const crear = async (e) => {
    e.preventDefault()
    if (await hacer('/api/materiales', { ...d, minimo: Number(d.minimo) })) setD(vacio)
  }
  return (
    <section className="seccion-pedidos">
      <h2>Inventario de materiales</h2>
      <form className="form-pago" style={{ flexWrap: 'wrap' }} onSubmit={crear}>
        <input required placeholder="Material" value={d.nombre} onChange={(e) => setD({ ...d, nombre: e.target.value })} />
        <select aria-label="Unidad" value={d.unidad} onChange={(e) => setD({ ...d, unidad: e.target.value })}>
          <option value="cm">cm</option><option value="unidades">unidades</option>
        </select>
        <input required type="number" min="0" step="1" placeholder="Stock mínimo" value={d.minimo}
          onChange={(e) => setD({ ...d, minimo: e.target.value })} />
        <button className="boton-principal">Agregar material</button>
      </form>
      {error && <p className="mensaje-error" role="alert">{error}</p>}
      <div className="vestidos-grid">{lista.map((m) => <Material key={m.id} m={m} abiertos={abiertos} hacer={hacer} />)}</div>
    </section>
  )
}

export function Catalogo() {
  const { lista, error, hacer } = useLista('/api/modelos')
  const vacio = { nombre: '', tipo: '', tela: '', foto: '' }
  const [d, setD] = useState(vacio)
  const campo = (k, texto, requerido = true) => (
    <input required={requerido} placeholder={texto} aria-label={texto} value={d[k]}
      onChange={(e) => setD({ ...d, [k]: e.target.value })} />
  )
  return (
    <section className="seccion-pedidos">
      <h2>Catálogo de vestidos</h2>
      <form className="form-pago" style={{ flexWrap: 'wrap' }}
        onSubmit={async (e) => { e.preventDefault(); if (await hacer('/api/modelos', d)) setD(vacio) }}>
        {campo('nombre', 'Nombre del modelo')}{campo('tipo', 'Tipo')}{campo('tela', 'Tela')}
        {campo('foto', 'Enlace de la foto (opcional)', false)}
        <button className="boton-principal">Agregar modelo</button>
      </form>
      {error && <p className="mensaje-error" role="alert">{error}</p>}
      <div className="vestidos-grid">
        {lista.map((m) => (
          <div className="panel" key={m.id}>
            {m.foto && <img src={m.foto} alt={m.nombre} style={{ width: '100%', height: 220, objectFit: 'cover', borderRadius: 10 }} />}
            <h3>{m.nombre}</h3>
            <p>{m.tipo} · {m.tela}</p>
          </div>
        ))}
      </div>
    </section>
  )
}
