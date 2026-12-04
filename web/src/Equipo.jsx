import { useEffect, useState } from 'react'
import { Campo, Chips, Encabezado, Vacio, useLista, useAccion } from './Inventario.jsx'

const soles = (c) => 'S/ ' + (c / 100).toLocaleString('es-PE', { minimumFractionDigits: 2 })

export function Acceso({ instalar, listo }) {
  const [d, setD] = useState({ nombre: '', usuario: '', clave: '' })
  const { error, ocupado, hacer } = useAccion(async () => {})
  const campo = (k) => ({ required: true, value: d[k], onChange: (e) => setD({ ...d, [k]: e.target.value }) })
  const enviar = async (e) => {
    e.preventDefault()
    if (instalar && !(await hacer('/api/instalar', d))) return
    if (await hacer('/api/login', d)) await listo()
  }
  return (
    <main className="acceso">
      <div className="tarjeta">
        <small className="sobre">ATELIERFLOW</small>
        <h2>{instalar ? 'Crear la cuenta de administradora' : 'Iniciar sesión'}</h2>
        <form className="formulario" onSubmit={enviar}>
          {instalar && <Campo etiqueta="Nombre" ancho><input {...campo('nombre')} /></Campo>}
          <Campo etiqueta="Usuario" ancho><input autoComplete="username" {...campo('usuario')} /></Campo>
          <Campo etiqueta="Contraseña" ancho>
            <input type="password" minLength="8" autoComplete={instalar ? 'new-password' : 'current-password'} {...campo('clave')} />
          </Campo>
          {error && <p className="error ancho" role="alert">{error}</p>}
          <div className="botones ancho"><button className="boton" disabled={ocupado}>{instalar ? 'Crear y entrar' : 'Entrar'}</button></div>
        </form>
      </div>
    </main>
  )
}

export function Citas({ pedidos, yo }) {
  const { lista, error, recargar } = useLista('/api/citas')
  const usuarios = useLista('/api/usuarios')
  const accion = useAccion(recargar)
  const vacio = { pedido_id: '', persona_id: '', tipo: 'prueba', inicio: '' }
  const [d, setD] = useState(vacio)
  const campo = (k) => ({ required: true, value: d[k], onChange: (e) => setD({ ...d, [k]: e.target.value }) })
  const guardar = async (e) => {
    e.preventDefault()
    const cuerpo = { ...d, pedido_id: Number(d.pedido_id), persona_id: Number(d.persona_id) }
    if (await accion.hacer('/api/citas', cuerpo)) setD(vacio)
  }
  return (
    <section>
      <Encabezado sobre="AGENDA" titulo="Citas y pruebas" texto="Cada cita dura una hora." />
      {yo.citas && (
        <form className="tarjeta formulario" onSubmit={guardar}>
          <Campo etiqueta="Pedido">
            <select {...campo('pedido_id')}>
              <option value="">Elegir</option>
              {pedidos.filter((p) => !['Entregado', 'Cancelado'].includes(p.estado))
                .map((p) => <option key={p.id} value={p.id}>#{p.id} {p.clienta}</option>)}
            </select>
          </Campo>
          <Campo etiqueta="Responsable">
            <select {...campo('persona_id')}>
              <option value="">Elegir</option>
              {usuarios.lista.map((u) => <option key={u.id} value={u.id}>{u.nombre} ({u.rol})</option>)}
            </select>
          </Campo>
          <Campo etiqueta="Tipo">
            <select {...campo('tipo')}><option value="cita">Cita</option><option value="prueba">Prueba</option><option value="entrega">Entrega</option></select>
          </Campo>
          <Campo etiqueta="Fecha y hora"><input type="datetime-local" {...campo('inicio')} /></Campo>
          <div className="botones ancho"><button className="boton" disabled={accion.ocupado}>Programar</button></div>
        </form>
      )}
      {(error || accion.error) && <p className="error" role="alert">{error || accion.error}</p>}
      {lista.length === 0 && <Vacio>No hay citas programadas.</Vacio>}
      <div className="rejilla">
        {lista.map((c) => (
          <article className="tarjeta" key={c.id}>
            <div className="fila-entre"><span className="insignia">{c.tipo}</span>{c.cancelada ? <span className="insignia cancelado">Cancelada</span> : null}</div>
            <h3>{c.inicio}</h3>
            <p>{c.clienta} · Pedido #{c.pedido_id}</p>
            <p className="suave">Responsable: {c.persona}</p>
            {yo.citas && !c.cancelada && (
              <button type="button" className="boton secundario"
                onClick={() => window.confirm('¿Cancelar esta cita?') && accion.hacer(`/api/citas/${c.id}/cancelar`, {})}>Cancelar cita</button>
            )}
          </article>
        ))}
      </div>
    </section>
  )
}

export function Taller({ p, yo }) {
  const base = `/api/pedidos/${p.id}`
  const usuarios = useLista('/api/usuarios')
  const [datos, setDatos] = useState(null)
  const cargar = async () => {
    const r = await fetch(base + '/taller')
    if (r.ok) setDatos(await r.json())
  }
  const accion = useAccion(cargar)
  const [nota, setNota] = useState({ tipo: 'avance', texto: '' })
  useEffect(() => {
    let vigente = true
    fetch(base + '/taller')
      .then((r) => (r.ok ? r.json() : null))
      .then((d) => { if (vigente && d) setDatos(d) })
    return () => { vigente = false }
  }, [base])
  if (!datos) return <p className="suave">Cargando…</p>
  const abierto = !['Entregado', 'Cancelado'].includes(p.estado)
  const costureras = usuarios.lista.filter((u) => u.rol === 'costurera')
  const asignada = costureras.find((u) => u.id === datos.costurera)
  return (<>
    <p>Costurera asignada: <strong>{asignada ? asignada.nombre : 'Sin asignar'}</strong></p>
    {yo.asignar && abierto && (
      <Campo etiqueta="Asignar costurera">
        <select value={datos.costurera || ''} onChange={(e) => e.target.value && accion.hacer(base + '/costurera', { usuario_id: Number(e.target.value) })}>
          <option value="">Elegir</option>
          {costureras.map((u) => <option key={u.id} value={u.id}>{u.nombre}</option>)}
        </select>
      </Campo>
    )}
    {abierto && (
      <form className="formulario" onSubmit={async (e) => {
        e.preventDefault()
        if (await accion.hacer(base + '/notas', nota)) setNota({ ...nota, texto: '' })
      }}>
        <Campo etiqueta="Tipo">
          <select value={nota.tipo} onChange={(e) => setNota({ ...nota, tipo: e.target.value })}>
            <option value="avance">Avance</option><option value="incidencia">Incidencia</option>
          </select>
        </Campo>
        <Campo etiqueta="Detalle"><input required value={nota.texto} onChange={(e) => setNota({ ...nota, texto: e.target.value })} /></Campo>
        <div className="botones ancho"><button className="boton" disabled={accion.ocupado}>Registrar</button></div>
      </form>
    )}
    {accion.error && <p className="error" role="alert">{accion.error}</p>}
    {datos.notas.map((n) => (
      <div className="registro" key={n.id}><strong>{n.tipo === 'incidencia' ? 'Incidencia' : 'Avance'}</strong><p>{n.texto}</p><small>{n.autora} · {n.fecha}</small></div>
    ))}
  </>)
}

export function Usuarios() {
  const { lista, error, recargar } = useLista('/api/usuarios')
  const accion = useAccion(recargar)
  const vacio = { nombre: '', usuario: '', clave: '', rol: 'costurera' }
  const [d, setD] = useState(vacio)
  const campo = (k) => ({ required: true, value: d[k], onChange: (e) => setD({ ...d, [k]: e.target.value }) })
  return (
    <section>
      <Encabezado sobre="EQUIPO" titulo="Usuarias y costureras" texto="Solo la administradora crea cuentas." />
      <form className="tarjeta formulario" onSubmit={async (e) => {
        e.preventDefault()
        if (await accion.hacer('/api/usuarios', d)) setD(vacio)
      }}>
        <Campo etiqueta="Nombre"><input {...campo('nombre')} /></Campo>
        <Campo etiqueta="Rol">
          <select {...campo('rol')}><option value="costurera">Costurera</option><option value="asesora">Asesora</option><option value="administradora">Administradora</option></select>
        </Campo>
        <Campo etiqueta="Usuario"><input autoComplete="off" {...campo('usuario')} /></Campo>
        <Campo etiqueta="Contraseña"><input type="password" minLength="8" autoComplete="new-password" {...campo('clave')} /></Campo>
        <div className="botones ancho"><button className="boton" disabled={accion.ocupado}>Crear cuenta</button></div>
      </form>
      {(error || accion.error) && <p className="error" role="alert">{error || accion.error}</p>}
      <div className="rejilla">
        {lista.map((u) => <article className="tarjeta" key={u.id}><h3>{u.nombre}</h3><p className="suave">{u.usuario} · {u.rol}</p></article>)}
      </div>
    </section>
  )
}

export function Reportes() {
  const [vista, setVista] = useState('estados')
  const { lista: r, error, cargando } = useLista('/api/reportes')
  if (cargando) return <Vacio>Cargando…</Vacio>
  if (error) return <p className="error" role="alert">{error}</p>
  const filas = vista === 'estados'
    ? (r.estados || []).map((x) => [x.estado, x.cantidad])
    : (r.meses || []).map((x) => [x.mes, soles(x.centimos)])
  return (
    <section>
      <Encabezado sobre="FINANZAS" titulo="Reportes" texto="Visible solo para la administradora." />
      <div className="indicadores">
        {[['Cobrado', r.cobrado], ['Por cobrar', r.por_cobrar], ['Recibido de pedidos cancelados', r.de_cancelados]]
          .map(([t, v]) => <div className="tarjeta" key={t}><small>{t}</small><strong>{soles(v || 0)}</strong></div>)}
      </div>
      <Chips opciones={[['estados', 'Pedidos por estado'], ['meses', 'Ingresos por mes']]} activa={vista} elegir={setVista} />
      <div className="tarjeta">
        {filas.length === 0 && <p className="suave">Sin datos.</p>}
        {filas.map(([k, v]) => <div className="registro fila-entre" key={k}><span>{k}</span><strong>{v}</strong></div>)}
      </div>
    </section>
  )
}
