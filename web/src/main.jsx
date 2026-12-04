import { useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import './estilo.css'

const SIGUIENTES = {
  Solicitado: ['Diseno'], Diseno: ['Medidas'], Medidas: ['Presupuesto'], Presupuesto: ['Confeccion'],
  Confeccion: ['Pruebas'], Pruebas: ['Confeccion', 'Terminado'], Terminado: ['Entregado'],
}
const soles = (c) => 'S/ ' + (c / 100).toFixed(2)

async function enviar(ruta, cuerpo) {
  const r = await fetch(ruta, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(cuerpo) })
  const datos = await r.json().catch(() => ({}))
  if (!r.ok) throw new Error(datos.error || 'No se pudo completar la operación')
}

function Dinero({ texto, onEnviar }) {
  const [v, setV] = useState('')
  return (
    <form onSubmit={async (e) => {
      e.preventDefault()
      if (await onEnviar(Math.round(Number(v) * 100))) setV('')
    }}>
      <input type="number" min="0.01" step="0.01" required aria-label={texto} placeholder={texto + ' (S/)'} value={v} onChange={(e) => setV(e.target.value)} />
      <button>{texto}</button>
    </form>
  )
}

function Tarjeta({ p, recargar }) {
  const [aviso, setAviso] = useState('')
  const hacer = async (accion, cuerpo) => {
    try {
      await enviar(`/api/pedidos/${p.id}/${accion}`, cuerpo)
      setAviso('')
      await recargar()
      return true
    } catch (e) {
      setAviso(e.message)
      return false
    }
  }
  const cerrado = p.estado === 'Entregado' || p.estado === 'Cancelado'
  return (
    <article data-testid={'pedido-' + p.id}>
      <h3>{p.clienta} <span>{p.estado}</span></h3>
      <p>{p.vestido} · Tel. {p.telefono}</p>
      <p>Total {soles(p.total)} · Pagado {soles(p.pagado)} · <strong>Saldo {soles(p.total - p.pagado)}</strong></p>
      {p.estado === 'Presupuesto' && p.pagado === 0 && <Dinero texto="Fijar presupuesto" onEnviar={(c) => hacer('presupuestar', { centimos: c })} />}
      {p.total > 0 && !cerrado && <Dinero texto="Registrar pago" onEnviar={(c) => hacer('pagar', { centimos: c })} />}
      {!cerrado && (
        <div className="acciones">
          {SIGUIENTES[p.estado].map((e) => <button key={e} onClick={() => hacer('avanzar', { estado: e })}>Pasar a {e}</button>)}
          <button className="cancelar" onClick={() => hacer('avanzar', { estado: 'Cancelado' })}>Cancelar pedido</button>
        </div>
      )}
      {aviso && <p role="alert">{aviso}</p>}
    </article>
  )
}

function App() {
  const vacio = { clienta: '', telefono: '', vestido: '' }
  const [nuevo, setNuevo] = useState(vacio)
  const [pedidos, setPedidos] = useState([])
  const [error, setError] = useState('')
  const recargar = async () => {
    const r = await fetch('/api/pedidos')
    if (r.ok) setPedidos(await r.json())
    else setError('No se pudo cargar la lista')
  }
  useEffect(() => { recargar() }, [])
  const crear = async (e) => {
    e.preventDefault()
    try { await enviar('/api/pedidos', nuevo); setNuevo(vacio); setError(''); await recargar() }
    catch (x) { setError(x.message) }
  }
  const campo = (k, texto) => <input required aria-label={texto} placeholder={texto} value={nuevo[k]} onChange={(e) => setNuevo({ ...nuevo, [k]: e.target.value })} />
  return (
    <main>
      <h1>AtelierFlow</h1>
      <form onSubmit={crear}>
        {campo('clienta', 'Nombre de la clienta')}{campo('telefono', 'Teléfono')}{campo('vestido', 'Vestido y tela')}
        <button>Registrar pedido</button>
      </form>
      {error && <p role="alert">{error}</p>}
      <section>{pedidos.map((p) => <Tarjeta key={p.id} p={p} recargar={recargar} />)}</section>
    </main>
  )
}

createRoot(document.getElementById('root')).render(<App />)
