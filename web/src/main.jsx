import { useState } from 'react'
import { createRoot } from 'react-dom/client'
import './estilo.css'
import { Acceso, Citas, Taller, Usuarios, Reportes } from './Equipo.jsx'
import { Inventario, Catalogo, Modal, Campo, Vacio, Chips, Encabezado, useLista, useAccion } from './Inventario.jsx'

const ETAPAS = ['Solicitado', 'Diseno', 'Medidas', 'Presupuesto', 'Confeccion', 'Pruebas', 'Terminado', 'Entregado']
const NOMBRE = { Diseno: 'Diseño', Confeccion: 'Confección' }
const ver = (e) => NOMBRE[e] || e
const SIGUIENTES = {
  Solicitado: ['Diseno'], Diseno: ['Medidas'], Medidas: ['Presupuesto'], Presupuesto: ['Confeccion'],
  Confeccion: ['Pruebas'], Pruebas: ['Confeccion', 'Terminado'], Terminado: ['Entregado']
}
const PROGRESO = {
  Solicitado: 5, Diseno: 15, Medidas: 25, Presupuesto: 35, Confeccion: 60,
  Pruebas: 80, Terminado: 95, Entregado: 100, Cancelado: 0
}
const MEDIDAS = [['busto', 'Busto'], ['cintura', 'Cintura'], ['cadera', 'Cadera'], ['largo', 'Largo']]
const PESTANAS = [['Resumen', 'Resumen'], ['Medidas', 'Medidas'], ['Dinero', 'Pagos'], ['Historial', 'Historial']]

const soles = (c) => 'S/ ' + (c / 100).toLocaleString('es-PE', { minimumFractionDigits: 2 })
const centimos = (v) => Math.round(Number(v) * 100)
const cerrado = (p) => p.estado === 'Entregado' || p.estado === 'Cancelado'
const completo = (p) => p.estado === 'Terminado' && p.total === p.pagado
const porcentajePagado = (p) => (p.total ? Math.floor((p.pagado * 100) / p.total) : 0)
const fecha = (f) => (f ? f.slice(0, 10).split('-').reverse().join('/') : 'Sin fecha')

// Solo para mostrar. El atraso lo decide el servidor (regla verificada).
function dias(p) {
  if (!p.fecha_entrega) return null
  const hoy = new Intl.DateTimeFormat('en-CA', { timeZone: 'America/Lima' }).format(new Date())
  return Math.round((Date.parse(p.fecha_entrega) - Date.parse(hoy)) / 86400000)
}

function plazo(p) {
  if (p.estado === 'Entregado') return ['entregado', 'Entregado']
  if (p.estado === 'Cancelado') return ['cancelado', 'Cancelado']
  const d = dias(p)
  if (d === null) return ['normal', 'Sin fecha de entrega']
  if (p.atrasado) return ['atrasado', `Atrasado ${Math.abs(d)} día(s)`]
  const texto = d === 0 ? 'Se entrega hoy' : `Faltan ${d} día(s)`
  return [p.por_vencer ? 'proximo' : 'normal', texto]
}

function Plazo({ p }) {
  const [clase, texto] = plazo(p)
  return <span className={'insignia ' + clase}>{texto}</span>
}

function Barra({ titulo, valor }) {
  return (
    <div className="avance">
      <div className="fila-entre"><small>{titulo}</small><strong>{valor}%</strong></div>
      <div className="barra"><i style={{ width: `${valor}%` }} /></div>
    </div>
  )
}

function Datos({ items }) {
  return (
    <dl className="datos">
      {items.map(([k, v]) => <div key={k}><dt>{k}</dt><dd>{v}</dd></div>)}
    </dl>
  )
}

function FormularioMonto({ texto, ocupado, enviar }) {
  const [v, setV] = useState('')
  return (
    <form className="en-linea" onSubmit={async (e) => {
      e.preventDefault()
      if (await enviar(centimos(v))) setV('')
    }}>
      <Campo etiqueta={texto + ' (S/)'}>
        <input type="number" min="0.01" step="0.01" required value={v} onChange={(e) => setV(e.target.value)} />
      </Campo>
      <button className="boton" disabled={ocupado}>{texto}</button>
    </form>
  )
}

function General({ p, yo, accion }) {
  const siguientes = SIGUIENTES[p.estado] || []
  const actual = ETAPAS.indexOf(p.estado)
  return (<>
    <Datos items={[['Clienta', p.clienta], ['Teléfono', p.telefono], ['Diseño solicitado', p.vestido], ['Etapa actual', ver(p.estado)]]} />
    <ol className="etapas">
      {ETAPAS.map((e, i) => (
        <li key={e} className={i < actual ? 'hecha' : i === actual ? 'actual' : ''}><i /><small>{ver(e)}</small></li>
      ))}
    </ol>
    {!yo.pedidos ? null : cerrado(p) ? <p className="suave">Pedido cerrado: solo lectura.</p> : (<>
      <h4>Siguiente acción</h4>
      {p.estado === 'Presupuesto' && <p className="suave">Para confeccionar se necesita al menos el 50 % pagado.</p>}
      {p.estado === 'Terminado' && !completo(p) && <p className="suave">Para entregar debe estar pagado por completo.</p>}
      <div className="botones">
        {siguientes.map((e) => (
          <button type="button" key={e} className="boton" disabled={accion.ocupado}
            onClick={() => accion.hacer(`/api/pedidos/${p.id}/avanzar`, { estado: e })}>Pasar a {ver(e)} →</button>
        ))}
        {!completo(p) && (
          <button type="button" className="boton peligro" disabled={accion.ocupado}
            onClick={() => window.confirm('¿Cancelar este pedido?') &&
              accion.hacer(`/api/pedidos/${p.id}/avanzar`, { estado: 'Cancelado' })}>Cancelar pedido</button>
        )}
      </div>
    </>)}
  </>)
}

function Medidas({ p, accion }) {
  const vacio = { busto: '', cintura: '', cadera: '', largo: '', notas: '' }
  const [m, setM] = useState(vacio)
  const permitido = ['Medidas', 'Presupuesto', 'Pruebas'].includes(p.estado)
  const campo = (k) => ({ value: m[k], onChange: (e) => setM({ ...m, [k]: e.target.value }) })
  const guardar = async (e) => {
    e.preventDefault()
    const datos = { notas: m.notas }
    MEDIDAS.forEach(([k]) => { datos[k] = Number(m[k]) })
    if (await accion.hacer(`/api/pedidos/${p.id}/medidas`, datos)) setM(vacio)
  }
  return (<>
    {permitido ? (
      <form className="formulario" onSubmit={guardar}>
        {MEDIDAS.map(([k, texto]) => (
          <Campo key={k} etiqueta={texto + ' (cm)'}><input type="number" min="1" max="300" step="0.1" required {...campo(k)} /></Campo>
        ))}
        <Campo etiqueta="Observaciones" ancho><textarea rows="2" {...campo('notas')} /></Campo>
        <div className="botones ancho"><button className="boton" disabled={accion.ocupado}>Guardar nueva versión</button></div>
      </form>
    ) : <p className="nota">Las medidas solo se registran en las etapas Medidas, Presupuesto y Pruebas.</p>}
    <h4>Versiones registradas</h4>
    {p.medidas.length === 0 && <p className="suave">Aún no hay medidas.</p>}
    {p.medidas.map((v, i) => (
      <div className="registro" key={p.medidas.length - i}>
        <div className="fila-entre"><strong>Versión {p.medidas.length - i}</strong><small>{v.fecha}</small></div>
        <Datos items={MEDIDAS.map(([k, texto]) => [texto, `${v[k]} cm`])} />
        {v.notas && <p className="suave">{v.notas}</p>}
      </div>
    ))}
  </>)
}

function Dinero({ p, accion }) {
  const saldo = p.total - p.pagado
  const base = `/api/pedidos/${p.id}`
  const puedeAnular = !cerrado(p) && p.estado !== 'Terminado'
  return (<>
    <Datos items={[['Precio total', soles(p.total)], ['Depositado', soles(p.pagado)], ['Saldo pendiente', soles(saldo)]]} />
    <Barra titulo="Pagado" valor={porcentajePagado(p)} />
    {p.estado === 'Presupuesto' && p.pagado === 0 && (
      <FormularioMonto texto="Fijar presupuesto" ocupado={accion.ocupado}
        enviar={(c) => accion.hacer(base + '/presupuestar', { centimos: c })} />
    )}
    {p.total > 0 && saldo > 0 && !cerrado(p) && (
      <FormularioMonto texto="Registrar pago" ocupado={accion.ocupado}
        enviar={(c) => accion.hacer(base + '/pagar', { centimos: c })} />
    )}
    {p.total === 0 && <p className="nota">El presupuesto se fija en la etapa Presupuesto.</p>}
    <h4>Historial de pagos</h4>
    {p.pagos.length === 0 && <p className="suave">Todavía no hay pagos.</p>}
    {p.pagos.map((x) => (
      <div className={'registro fila-entre' + (x.anulado ? ' anulado' : '')} key={x.id}>
        <div><strong>{soles(x.centimos)}</strong><small>{x.fecha}{x.anulado ? ' · Anulado' : ''}</small></div>
        {!x.anulado && puedeAnular && (
          <button type="button" className="boton secundario" disabled={accion.ocupado}
            onClick={() => window.confirm('¿Anular este pago?') && accion.hacer(`${base}/pagos/${x.id}/anular`, {})}>Anular</button>
        )}
      </div>
    ))}
  </>)
}

function Historial({ p }) {
  const eventos = [
    ...p.pagos.map((x) => ({ clave: 'p' + x.id, fecha: x.fecha, texto: `Pago de ${soles(x.centimos)}${x.anulado ? ' (anulado después)' : ''}` })),
    ...p.medidas.map((x, i) => ({ clave: 'm' + i, fecha: x.fecha, texto: `Medidas: versión ${p.medidas.length - i}` }))
  ].sort((a, b) => b.fecha.localeCompare(a.fecha))
  return (<>
    <p className="nota">Se muestran pagos y medidas. El sistema aún no registra la fecha de cada cambio de estado.</p>
    {eventos.length === 0 && <p className="suave">Sin movimientos.</p>}
    <ul className="linea">{eventos.map((e) => <li key={e.clave}><small>{e.fecha}</small>{e.texto}</li>)}</ul>
  </>)
}

function Entrega({ p, yo }) {
  const situacion = p.estado === 'Entregado' ? 'Entregado a la clienta'
    : p.estado === 'Cancelado' ? 'Pedido cancelado'
    : !yo.dinero ? (p.estado === 'Terminado' ? 'Terminado' : 'Pendiente')
    : completo(p) ? 'Listo para entregar' : 'Pendiente'
  return (<>
    <Datos items={[['Fecha programada', fecha(p.fecha_entrega)], ['Plazo', plazo(p)[1]], ['Estado de entrega', situacion], ...(yo.dinero ? [['Saldo pendiente', soles(p.total - p.pagado)]] : [])]} />
    {p.atrasado && <p className="error">Este pedido superó su fecha de entrega.</p>}
    {cerrado(p) && <p className="nota">Pedido cerrado: no admite cambios.</p>}
  </>)
}

function Resumen(props) {
  return <><General {...props} /><h4>Entrega</h4><Entrega {...props} /></>
}

const CONTENIDO = { Resumen, Medidas, Dinero, Historial }

function Expediente({ p, yo, cerrar, recargar }) {
  const [pestana, setPestana] = useState('Resumen')
  const accion = useAccion(recargar)
  const Contenido = CONTENIDO[pestana]
  const pestanas = [...PESTANAS.filter(([t]) => yo.dinero || t !== 'Dinero'), ['Taller', 'Taller']]
  return (
    <Modal titulo={'Expediente de ' + p.clienta} cerrar={cerrar} grande>
      <header className="expediente">
        <small className="sobre">PEDIDO #{p.id}</small>
        <h2>{p.vestido}</h2>
        <p>{p.clienta}</p>
        <div className="claves">
          <span className={'insignia estado-' + p.estado}>{ver(p.estado)}</span>
          <Plazo p={p} />
          <span>Entrega: <strong>{fecha(p.fecha_entrega)}</strong></span>
        </div>
        <Barra titulo="Avance" valor={PROGRESO[p.estado]} />
      </header>
      <Chips opciones={pestanas} activa={pestana} elegir={setPestana} />
      {accion.error && <p className="error" role="alert">{accion.error}</p>}
      <div className="panel-pestana">
        {pestana === 'Taller' ? <Taller p={p} yo={yo} /> : <Contenido p={p} yo={yo} accion={accion} />}
      </div>
    </Modal>
  )
}

function Tarjeta({ p, conDinero, abrir }) {
  return (
    <button type="button" className={'tarjeta pedido ' + plazo(p)[0]} onClick={abrir}>
      <span className="fila-entre"><small>#{p.id}</small><span className={'insignia estado-' + p.estado}>{ver(p.estado)}</span></span>
      <strong className="titulo">{p.vestido}</strong>
      <span className="suave">{p.clienta}</span>
      <Barra titulo="Avance" valor={PROGRESO[p.estado]} />
      <span className="fila-entre"><Plazo p={p} />{conDinero && <span>Saldo <strong>{soles(p.total - p.pagado)}</strong></span>}</span>
    </button>
  )
}

function NuevoPedido({ cerrar, recargar }) {
  const [d, setD] = useState({ clienta: '', telefono: '', vestido: '', fecha_entrega: '' })
  const { error, ocupado, hacer } = useAccion(recargar)
  const campo = (k) => ({ required: true, value: d[k], onChange: (e) => setD({ ...d, [k]: e.target.value }) })
  return (
    <Modal titulo="Nuevo pedido" cerrar={cerrar}>
      <h2>Nuevo pedido</h2>
      <form className="formulario" onSubmit={async (e) => {
        e.preventDefault()
        if (await hacer('/api/pedidos', d)) cerrar()
      }}>
        <Campo etiqueta="Nombre de la clienta" ancho><input autoFocus {...campo('clienta')} /></Campo>
        <Campo etiqueta="Teléfono"><input type="tel" {...campo('telefono')} /></Campo>
        <Campo etiqueta="Fecha de entrega"><input type="date" {...campo('fecha_entrega')} /></Campo>
        <Campo etiqueta="Diseño del vestido" ancho><input {...campo('vestido')} /></Campo>
        {error && <p className="error ancho" role="alert">{error}</p>}
        <div className="botones ancho">
          <button type="button" className="boton secundario" onClick={cerrar}>Cerrar</button>
          <button className="boton" disabled={ocupado}>Crear pedido</button>
        </div>
      </form>
    </Modal>
  )
}

const coincide = (p, f) => f === 'Todos' || p.estado === f ||
  (f === 'Atrasados' && p.atrasado) || (f === 'Por vencer' && p.por_vencer)
const FILTROS = [['Todos', 'Todos'], ['Atrasados', 'Atrasados'], ['Por vencer', 'Por vencer']]

function Pedidos({ pedidos, yo, error, cargando, abrir, crear }) {
  const [filtro, setFiltro] = useState('Todos')
  const [texto, setTexto] = useState('')
  const activos = pedidos.filter((p) => !cerrado(p))
  const porCobrar = pedidos.filter((p) => p.estado !== 'Cancelado').reduce((s, p) => s + p.total - p.pagado, 0)
  const visibles = pedidos.filter((p) => coincide(p, filtro) &&
    `${p.clienta} ${p.vestido} ${p.telefono} #${p.id}`.toLowerCase().includes(texto.toLowerCase()))
  const indicadores = [
    ['Pedidos activos', activos.length, ''],
    ['Próximas entregas', pedidos.filter((p) => p.por_vencer).length, 'proximo'],
    ['Pedidos retrasados', pedidos.filter((p) => p.atrasado).length, 'atrasado'],
    ['Saldo por cobrar', soles(porCobrar), '']
  ]
  return (<>
    <section className="indicadores">
      {indicadores.filter(([t]) => yo.dinero || t !== 'Saldo por cobrar').map(([t, v, c]) => <div className={'tarjeta ' + c} key={t}><small>{t}</small><strong>{v}</strong></div>)}
    </section>
    <section>
      <Encabezado titulo="Pedidos" texto={`${pedidos.length} registrados`}>
        {yo.pedidos && <button type="button" className="boton" onClick={crear}>+ Nuevo pedido</button>}
      </Encabezado>
      <div className="herramientas">
        <input className="buscador" type="search" placeholder="Buscar clienta o vestido…" aria-label="Buscar pedido"
          value={texto} onChange={(e) => setTexto(e.target.value)} />
        <Chips opciones={FILTROS} activa={filtro} elegir={setFiltro} contar={(f) => pedidos.filter((p) => coincide(p, f)).length} />
        <select className="etapa" aria-label="Filtrar por etapa" value={FILTROS.some(([v]) => v === filtro) ? '' : filtro}
          onChange={(e) => setFiltro(e.target.value || 'Todos')}>
          <option value="">Todas las etapas</option>
          {[...ETAPAS, 'Cancelado'].map((x) => <option key={x} value={x}>{ver(x)}</option>)}
        </select>
      </div>
      {error && <p className="error" role="alert">{error}</p>}
      {cargando ? <Vacio>Cargando…</Vacio> : visibles.length === 0 ? <Vacio>No hay pedidos para mostrar.</Vacio> : (
        <div className="rejilla">{visibles.map((p) => <Tarjeta key={p.id} p={p} conDinero={yo.dinero} abrir={() => abrir(p.id)} />)}</div>
      )}
    </section>
  </>)
}

const ICONOS = {
  Pedidos: 'M6 3h12v18H6zM9 8h6M9 12h6M9 16h4',
  Citas: 'M4 5h16v16H4zM4 10h16M8 3v4M16 3v4',
  Inventario: 'M3 8l9-5 9 5v8l-9 5-9-5zM3 8l9 5 9-5M12 13v8',
  'Catálogo': 'M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z',
  Equipo: 'M12 12a4 4 0 100-8 4 4 0 000 8zM4 21c1-5 15-5 16 0',
  Reportes: 'M4 20V10M10 20V4M16 20v-7M3 20h18'
}

function Menu({ vistas, vista, ir, yo, salir }) {
  return (
    <aside className="menu">
      <div className="marca"><span>A</span><h1>AtelierFlow</h1></div>
      <nav>
        {vistas.map((v) => (
          <button type="button" key={v} className={vista === v ? 'activo' : ''} aria-current={vista === v ? 'page' : undefined} onClick={() => ir(v)}>
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d={ICONOS[v]} /></svg>{v}
          </button>
        ))}
      </nav>
      <div className="cuenta">
        <strong>{yo.nombre}</strong><small>{yo.rol}</small>
        <button type="button" className="boton secundario" onClick={salir}>Salir</button>
      </div>
    </aside>
  )
}

function Panel({ yo, salir }) {
  const { lista: pedidos, error, cargando, recargar } = useLista('/api/pedidos')
  const [vista, setVista] = useState('Pedidos')
  const [nuevo, setNuevo] = useState(false)
  const [abierto, setAbierto] = useState(null)
  const seleccionado = pedidos.find((p) => p.id === abierto)
  // Mover material o cancelar cambia datos de otras vistas: se recarga al cambiar de sección
  const ir = (v) => { setVista(v); recargar() }
  const vistas = ['Pedidos', 'Citas', 'Inventario', 'Catálogo',
    ...(yo.usuarios ? ['Equipo'] : []), ...(yo.reportes ? ['Reportes'] : [])]
  return (
    <div className="app">
      <Menu vistas={vistas} vista={vista} ir={ir} yo={yo} salir={salir} />
      <main className="contenido">
      {vista === 'Pedidos' && <Pedidos pedidos={pedidos} yo={yo} error={error} cargando={cargando} abrir={setAbierto} crear={() => setNuevo(true)} />}
      {vista === 'Inventario' && <Inventario pedidos={pedidos} />}
      {vista === 'Catálogo' && <Catalogo puedeCrear={yo.catalogo} />}
      {vista === 'Citas' && <Citas pedidos={pedidos} yo={yo} />}
      {vista === 'Equipo' && <Usuarios />}
      {vista === 'Reportes' && <Reportes />}
      </main>
      {nuevo && <NuevoPedido cerrar={() => setNuevo(false)} recargar={recargar} />}
      {seleccionado && <Expediente p={seleccionado} yo={yo} cerrar={() => setAbierto(null)} recargar={recargar} />}
    </div>
  )
}

function App() {
  const { lista: sesion, error, cargando, recargar } = useLista('/api/sesion')
  if (cargando) return <Vacio>Cargando…</Vacio>
  if (error) return <p className="error" role="alert">{error}</p>
  if (!sesion.usuario) return <Acceso instalar={sesion.instalar} listo={recargar} />
  const salir = async () => {
    await fetch('/api/salir', { method: 'POST' })
    await recargar()
  }
  return <Panel yo={sesion.usuario} salir={salir} />
}

createRoot(document.getElementById('root')).render(<App />)