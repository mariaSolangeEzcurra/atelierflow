
import { useEffect, useMemo, useState } from 'react'
import { createRoot } from 'react-dom/client'
import './estilo.css'
import { Inventario, Catalogo } from './Inventario.jsx'

const ETAPAS = [
  'Solicitado', 'Diseno', 'Medidas', 'Presupuesto',
  'Confeccion', 'Pruebas', 'Terminado', 'Entregado'
]

const SIGUIENTES = {
  Solicitado: ['Diseno'],
  Diseno: ['Medidas'],
  Medidas: ['Presupuesto'],
  Presupuesto: ['Confeccion'],
  Confeccion: ['Pruebas'],
  Pruebas: ['Confeccion', 'Terminado'],
  Terminado: ['Entregado']
}

const PROGRESO = {
  Solicitado: 5,
  Diseno: 15,
  Medidas: 25,
  Presupuesto: 35,
  Confeccion: 60,
  Pruebas: 80,
  Terminado: 95,
  Entregado: 100,
  Cancelado: 0
}

const soles = (c = 0) =>
  'S/ ' + (Number(c || 0) / 100).toFixed(2)

const fechaBonita = (fecha) => {
  if (!fecha) return 'No registrada'
  const d = new Date(`${fecha}T00:00:00`)
  if (Number.isNaN(d.getTime())) return 'No registrada'
  return d.toLocaleDateString('es-PE', {
    day: '2-digit',
    month: 'long',
    year: 'numeric'
  })
}

const diasRestantes = (fecha) => {
  if (!fecha) return null
  const hoy = new Date()
  hoy.setHours(0, 0, 0, 0)
  const entrega = new Date(`${fecha}T00:00:00`)
  if (Number.isNaN(entrega.getTime())) return null
  return Math.ceil((entrega - hoy) / 86400000)
}

async function enviar(ruta, cuerpo) {
  const r = await fetch(ruta, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(cuerpo)
  })
  const datos = await r.json().catch(() => ({}))
  if (!r.ok) throw new Error(datos.error || 'No se pudo completar la operación')
  return datos
}

function Modal({ children, cerrar, grande = false }) {
  useEffect(() => {
    const tecla = (e) => {
      if (e.key === 'Escape') cerrar()
    }
    document.addEventListener('keydown', tecla)
    document.body.style.overflow = 'hidden'
    return () => {
      document.removeEventListener('keydown', tecla)
      document.body.style.overflow = ''
    }
  }, [cerrar])

  return (
    <div className="modal-fondo" onMouseDown={cerrar}>
      <div
        className={`modal-contenido ${grande ? 'modal-grande' : ''}`}
        onMouseDown={(e) => e.stopPropagation()}
      >
        <button className="modal-cerrar" onClick={cerrar} aria-label="Cerrar">
          ×
        </button>
        {children}
      </div>
    </div>
  )
}

function BarraProgreso({ estado }) {
  const valor = PROGRESO[estado] ?? 0
  return (
    <div className="progreso-contenedor">
      <div className="progreso-texto">
        <span>Progreso de confección</span>
        <strong>{valor}%</strong>
      </div>
      <div className="progreso-fondo">
        <div className="progreso-valor" style={{ width: `${valor}%` }} />
      </div>
    </div>
  )
}

function Resumen({ titulo, valor, detalle, icono, clase }) {
  return (
    <article className={`resumen-card ${clase || ''}`}>
      <div className="resumen-arriba">
        <span>{titulo}</span>
        <span className="resumen-icono">{icono}</span>
      </div>
      <strong>{valor}</strong>
      <small>{detalle}</small>
    </article>
  )
}

function FormularioPedido({ cerrar, recargar }) {
  const [nuevo, setNuevo] = useState({
    clienta: '',
    telefono: '',
    vestido: '',
    fecha_entrega: ''
  })
  const [cargando, setCargando] = useState(false)
  const [error, setError] = useState('')

  const cambiar = (e) => {
    setNuevo({ ...nuevo, [e.target.name]: e.target.value })
  }

  const crear = async (e) => {
    e.preventDefault()
    setCargando(true)
    setError('')
    try {
      await enviar('/api/pedidos', nuevo)
      await recargar()
      cerrar()
    } catch (x) {
      setError(x.message)
    } finally {
      setCargando(false)
    }
  }

  return (
    <Modal cerrar={cerrar}>
      <div className="modal-encabezado">
        <span className="etiqueta-superior">NUEVO REGISTRO</span>
        <h2>Crear pedido</h2>
        <p>Comienza una nueva experiencia de confección personalizada.</p>
      </div>

      <form className="formulario-modal" onSubmit={crear}>
        <label>
          Nombre de la clienta
          <input name="clienta" required placeholder="Ej. Valentina Torres"
            value={nuevo.clienta} onChange={cambiar} />
        </label>
        <label>
          Número de teléfono
          <input name="telefono" required placeholder="Ej. 987 654 321"
            value={nuevo.telefono} onChange={cambiar} />
        </label>
        <label>
          Diseño del vestido
          <input name="vestido" required placeholder="Ej. Vestido de novia corte princesa"
            value={nuevo.vestido} onChange={cambiar} />
        </label>

        <label>
          Fecha de entrega
          <input name="fecha_entrega" type="date" required
            value={nuevo.fecha_entrega} onChange={cambiar} />
        </label>

        {error && <p className="mensaje-error">{error}</p>}

        <div className="modal-botones">
          <button type="button" className="boton-secundario" onClick={cerrar}>
            Cancelar
          </button>
          <button className="boton-principal" disabled={cargando}>
            {cargando ? 'Registrando...' : 'Crear pedido'}
          </button>
        </div>
      </form>
    </Modal>
  )
}

const CAMPOS = [['busto', 'Busto'], ['cintura', 'Cintura'], ['cadera', 'Cadera'], ['largo', 'Largo']]

function Medidas({ lista, guardar }) {
  const vacio = { busto: '', cintura: '', cadera: '', largo: '', notas: '' }
  const [m, setM] = useState(vacio)
  const enviarMedidas = async (e) => {
    e.preventDefault()
    const datos = { notas: m.notas }
    CAMPOS.forEach(([k]) => { datos[k] = Number(m[k]) })
    if (await guardar(datos)) setM(vacio)
  }
  return (
    <div className="panel">
      <h3>Medidas (cm)</h3>
      <form className="form-pago" style={{ flexWrap: 'wrap' }} onSubmit={enviarMedidas}>
        {CAMPOS.map(([k, texto]) => (
          <input key={k} type="number" min="1" max="300" step="0.1" required placeholder={texto}
            aria-label={texto} value={m[k]} onChange={(e) => setM({ ...m, [k]: e.target.value })} />
        ))}
        <input placeholder="Observaciones" aria-label="Observaciones" value={m.notas}
          onChange={(e) => setM({ ...m, notas: e.target.value })} />
        <button className="boton-principal">Guardar nueva versión</button>
      </form>
      <div className="historial">
        {lista.map((v, i) => (
          <div className="historial-item" key={i}>
            <span>Versión {lista.length - i}<small>{v.fecha}{v.notas ? ' · ' + v.notas : ''}</small></span>
            <strong>{CAMPOS.map(([k, texto]) => `${texto} ${v[k]}`).join(' · ')}</strong>
          </div>
        ))}
      </div>
      {lista.length === 0 && <p className="texto-suave">Aún no hay medidas registradas.</p>}
    </div>
  )
}

function DetallePedido({ pedido, cerrar, recargar }) {
  const [aviso, setAviso] = useState('')
  const [cargando, setCargando] = useState(false)
  const [monto, setMonto] = useState('')
  const [mostrarPago, setMostrarPago] = useState(false)

  const total = Number(pedido.total || 0)
  const pagado = Number(pedido.pagado || 0)
  const saldo = Math.max(0, total - pagado)
  const dias = diasRestantes(pedido.fecha_entrega || pedido.fechaEntrega)
  const cerrado = ['Entregado', 'Cancelado'].includes(pedido.estado)
  const historial = pedido.pagos || []

  const hacer = async (accion, cuerpo) => {
    setCargando(true)
    setAviso('')
    try {
      await enviar(`/api/pedidos/${pedido.id}/${accion}`, cuerpo)
      await recargar()
      return true
    } catch (e) {
      setAviso(e.message)
      return false
    } finally {
      setCargando(false)
    }
  }

  const registrarPago = async (e) => {
    e.preventDefault()
    const centimos = Math.round(Number(monto) * 100)
    if (!centimos || centimos <= 0) return
    if (centimos > saldo) {
      setAviso('El pago no puede superar el saldo pendiente.')
      return
    }
    if (await hacer('pagar', { centimos })) {
      setMonto('')
      setMostrarPago(false)
    }
  }

  const avanzar = async (estado) => {
    await hacer('avanzar', { estado })
  }

  return (
    <Modal cerrar={cerrar} grande>
      <div className="detalle-encabezado">
        <div>
          <span className="etiqueta-superior">EXPEDIENTE DEL VESTIDO</span>
          <h2>{pedido.vestido}</h2>
          <p>Pedido #{pedido.id} · {pedido.clienta}</p>
        </div>
        <span className={`estado estado-${pedido.estado}`}>
          {pedido.estado}
        </span>
      </div>

      <div className="detalle-grid">
        <section className="detalle-principal">
          <div className="panel-destacado">
            <div className="panel-titulo">
              <div>
                <span className="etiqueta-superior">SEGUIMIENTO</span>
                <h3>Estado del vestido</h3>
              </div>
              <strong className="porcentaje">
                {PROGRESO[pedido.estado] ?? 0}%
              </strong>
            </div>
            <BarraProgreso estado={pedido.estado} />
            <div className="etapas">
              {ETAPAS.map((etapa, i) => {
                const actual = ETAPAS.indexOf(pedido.estado)
                return (
                  <div key={etapa}
                    className={`etapa ${i <= actual ? 'etapa-activa' : ''}`}>
                    <span />
                    <small>{etapa}</small>
                  </div>
                )
              })}
            </div>
          </div>

          <div className="panel">
            <h3>Información de la clienta</h3>
            <div className="datos-grid">
              <div><small>Nombre</small><strong>{pedido.clienta}</strong></div>
              <div><small>Teléfono</small><strong>{pedido.telefono || 'No registrado'}</strong></div>
              <div><small>Código del pedido</small><strong>#{pedido.id}</strong></div>
              <div><small>Tipo de diseño</small><strong>{pedido.vestido}</strong></div>
            </div>
          </div>

          <Medidas lista={pedido.medidas || []} guardar={(m) => hacer('medidas', m)} />

          <div className="panel">
            <h3>Fechas y entrega</h3>
            <div className="entrega-grid">
              <div className="fecha-item">
                <span className="fecha-icono">✦</span>
                <div>
                  <small>Fecha de entrega</small>
                  <strong>{fechaBonita(pedido.fecha_entrega || pedido.fechaEntrega)}</strong>
                </div>
              </div>
              <div className="fecha-item">
                <span className="fecha-icono">◷</span>
                <div>
                  <small>Tiempo restante</small>
                  <strong>
                    {cerrado ? 'Pedido cerrado' : dias === null ? 'Fecha pendiente' :
                      dias < 0 ? `Retrasado ${Math.abs(dias)} días` :
                      dias === 0 ? '¡Entrega hoy!' : `${dias} días`}
                  </strong>
                </div>
              </div>
            </div>
            {pedido.atrasado && (
              <p className="mensaje-error">Este pedido ya superó su fecha de entrega.</p>
            )}
          </div>

          <div className="panel">
            <div className="panel-titulo">
              <h3>Historial de pagos</h3>
              {!cerrado && total > 0 && saldo > 0 && (
                <button className="boton-pequeno" onClick={() => setMostrarPago(!mostrarPago)}>
                  + Registrar pago
                </button>
              )}
            </div>

            <div className="dinero-grid">
              <div><small>Precio total</small><strong>{soles(total)}</strong></div>
              <div><small>Depositado</small><strong className="dinero-verde">{soles(pagado)}</strong></div>
              <div><small>Falta pagar</small><strong className="dinero-rosa">{soles(saldo)}</strong></div>
            </div>

            <div className="pago-barra">
              <div style={{ width: `${total > 0 ? Math.min(100, pagado / total * 100) : 0}%` }} />
            </div>
            <small className="texto-suave">
              {total > 0 ? `${Math.round(pagado / total * 100)}% del vestido pagado` : 'Presupuesto pendiente'}
            </small>

            {pedido.estado === 'Presupuesto' && total === 0 && (
              <p className="texto-suave">Aún no se ha establecido el presupuesto de este vestido.</p>
            )}

            {mostrarPago && (
              <form className="form-pago" onSubmit={registrarPago}>
                <input type="number" min="0.01" max={(saldo / 100).toFixed(2)}
                  step="0.01" required placeholder="Monto del pago en S/"
                  value={monto} onChange={(e) => setMonto(e.target.value)} />
                <button className="boton-principal" disabled={cargando}>Confirmar pago</button>
              </form>
            )}

            {historial.length > 0 ? (
              <div className="historial">
                {historial.map((pago, i) => (
                  <div className="historial-item" key={pago.id}>
                    <span>Depósito {i + 1}{pago.anulado ? ' (anulado)' : ''}<small>{pago.fecha}</small></span>
                    <strong style={pago.anulado ? { textDecoration: 'line-through' } : undefined}>{soles(pago.centimos)}</strong>
                    {!pago.anulado && !cerrado && (
                      <button className="boton-pequeno" disabled={cargando}
                        onClick={() => window.confirm('¿Anular este pago?') && hacer(`pagos/${pago.id}/anular`, {})}>
                        Anular
                      </button>
                    )}
                  </div>
                ))}
              </div>
            ) : (
              <p className="texto-suave">Todavía no hay pagos registrados.</p>
            )}
          </div>
        </section>

        <aside className="detalle-lateral">
          <div className="panel panel-acciones">
            <span className="etiqueta-superior">ACCIONES</span>
            <h3>Gestionar pedido</h3>

            {pedido.estado === 'Presupuesto' && total === 0 && (
              <form className="form-pago" onSubmit={async (e) => {
                e.preventDefault()
                const v = Math.round(Number(monto) * 100)
                if (v > 0 && await hacer('presupuestar', { centimos: v })) {
                  setMonto('')
                }
              }}>
                <input type="number" min="0.01" step="0.01" required
                  placeholder="Fijar presupuesto (S/)" value={monto}
                  onChange={(e) => setMonto(e.target.value)} />
                <button className="boton-principal" disabled={cargando}>Guardar presupuesto</button>
              </form>
            )}

            {!cerrado && (
              <div className="acciones-lista">
                {(SIGUIENTES[pedido.estado] || []).map((estado) => (
                  <button key={estado} disabled={cargando}
                    className="boton-principal boton-ancho"
                    onClick={() => avanzar(estado)}>
                    Pasar a {estado} →
                  </button>
                ))}
                <button className="boton-cancelar" disabled={cargando}
                  onClick={() => avanzar('Cancelado')}>
                  Cancelar pedido
                </button>
              </div>
            )}

            {cerrado && (
              <p className="texto-suave">Este pedido ya está cerrado.</p>
            )}
            {aviso && <p className="mensaje-error" role="alert">{aviso}</p>}
          </div>

          <div className="panel">
            <span className="etiqueta-superior">RESUMEN</span>
            <h3>Estado financiero</h3>
            <div className="resumen-linea"><span>Estado</span><strong>{pedido.estado}</strong></div>
            <div className="resumen-linea"><span>Pagado</span><strong>{soles(pagado)}</strong></div>
            <div className="resumen-linea"><span>Saldo</span><strong>{soles(saldo)}</strong></div>
          </div>
        </aside>
      </div>
    </Modal>
  )
}

function TarjetaVestido({ pedido, abrir }) {
  const dias = diasRestantes(pedido.fecha_entrega || pedido.fechaEntrega)
  const saldo = Number(pedido.total || 0) - Number(pedido.pagado || 0)

  return (
    <article className="vestido-card" onClick={() => abrir(pedido)}>
      <div className="vestido-imagen">
        <div className="vestido-placeholder">✧</div>
        <span className={`estado estado-${pedido.estado}`}>{pedido.estado}</span>
        <span className="vestido-id">#{pedido.id}</span>
      </div>

      <div className="vestido-contenido">
        <span className="etiqueta-superior">DISEÑO PERSONALIZADO</span>
        <h3>{pedido.vestido}</h3>
        <p className="nombre-clienta">{pedido.clienta}</p>

        <BarraProgreso estado={pedido.estado} />

        <div className="vestido-inferior">
          <div>
            <small>Saldo pendiente</small>
            <strong>{soles(saldo)}</strong>
          </div>
          <div className="entrega-mini">
            <small>Entrega</small>
            <strong>
              {['Entregado', 'Cancelado'].includes(pedido.estado) ? 'Cerrado' : dias === null ? 'Sin fecha' :
                dias < 0 ? `${Math.abs(dias)} días de retraso` :
                dias === 0 ? 'Hoy' : `${dias} días`}
            </strong>
          </div>
        </div>
        <button className="ver-detalle" onClick={(e) => {
          e.stopPropagation()
          abrir(pedido)
        }}>
          Ver expediente completo →
        </button>
      </div>
    </article>
  )
}

const coincide = (p, f) =>
  f === 'Todos' || p.estado === f ||
  (f === 'Atrasados' && p.atrasado) || (f === 'Por vencer' && p.por_vencer)

function App() {
  const [pedidos, setPedidos] = useState([])
  const [error, setError] = useState('')
  const [cargando, setCargando] = useState(true)
  const [vista, setVista] = useState('Pedidos')
  const [filtro, setFiltro] = useState('Todos')
  const [busqueda, setBusqueda] = useState('')
  const [modalNuevo, setModalNuevo] = useState(false)
  const [seleccionado, setSeleccionado] = useState(null)

  const recargar = async () => {
    try {
      const r = await fetch('/api/pedidos')
      if (!r.ok) throw new Error('No se pudo cargar la lista de pedidos')
      setPedidos(await r.json())
      setError('')
    } catch (e) {
      setError(e.message)
    } finally {
      setCargando(false)
    }
  }

  useEffect(() => {
    recargar()
  }, [])

  useEffect(() => {
    if (seleccionado) {
      const actualizado = pedidos.find(p => p.id === seleccionado.id)
      if (actualizado) setSeleccionado(actualizado)
    }
  }, [pedidos])

  const activos = pedidos.filter(p => !['Entregado', 'Cancelado'].includes(p.estado))
  const retrasados = pedidos.filter(p => p.atrasado)
  const proximos = pedidos.filter(p => p.por_vencer)
  const pendientes = pedidos.reduce((s, p) =>
    s + Math.max(0, Number(p.total || 0) - Number(p.pagado || 0)), 0)

  const filtrados = useMemo(() => {
    return pedidos.filter(p => {
      const coincideEstado = coincide(p, filtro)
      const texto = `${p.clienta} ${p.vestido} ${p.telefono || ''} ${p.id}`.toLowerCase()
      return coincideEstado && texto.includes(busqueda.toLowerCase())
    })
  }, [pedidos, filtro, busqueda])

  return (
    <main className="app">
      <header className="topbar">
        <div className="marca">
          <div className="marca-icono">A</div>
          <div>
            <h1>AtelierFlow</h1>
            <span>GESTIÓN DE ALTA COSTURA</span>
          </div>
        </div>
        <div className="topbar-derecha">
          <span className="fecha-hoy">
            {new Date().toLocaleDateString('es-PE', {
              weekday: 'long', day: 'numeric', month: 'long'
            })}
          </span>
          <button className="boton-principal" onClick={() => setModalNuevo(true)}>
            + Nuevo pedido
          </button>
        </div>
      </header>

      <nav className="filtros-etapa">
        {['Pedidos', 'Inventario', 'Catálogo'].map(v => (
          <button key={v} className={vista === v ? 'filtro-activo' : ''} onClick={() => setVista(v)}>{v}</button>
        ))}
      </nav>
      {vista === 'Inventario' && <Inventario pedidos={pedidos} />}
      {vista === 'Catálogo' && <Catalogo />}
      {vista === 'Pedidos' && (<>
      <section className="bienvenida">
        <div>
          <span className="etiqueta-superior">PANEL DE CONTROL</span>
          <h2>El arte de crear algo único.</h2>
          <p>Organiza tus diseños, acompaña cada confección y cuida cada detalle.</p>
        </div>
        <div className="bienvenida-decoracion">✧</div>
      </section>

      <section className="resumen-grid">
        <Resumen titulo="Pedidos activos" valor={activos.length}
          detalle="En proceso de confección" icono="✧" />
        <Resumen titulo="Próximas entregas" valor={proximos.length}
          detalle="En los próximos 7 días" icono="◷" />
        <Resumen titulo="Pedidos retrasados" valor={retrasados.length}
          detalle="Requieren atención" icono="!" clase="resumen-alerta" />
        <Resumen titulo="Saldo por cobrar" valor={soles(pendientes)}
          detalle="Total pendiente de clientes" icono="S/" />
      </section>

      <section className="seccion-pedidos">
        <div className="seccion-titulo">
          <div>
            <span className="etiqueta-superior">TU ATELIER</span>
            <h2>Pedidos y vestidos</h2>
            <p>Explora y supervisa cada creación.</p>
          </div>
          <span className="contador">{pedidos.length} pedidos registrados</span>
        </div>

        <div className="herramientas">
          <div className="buscador">
            <span>⌕</span>
            <input placeholder="Buscar por clienta, vestido o código..."
              value={busqueda} onChange={(e) => setBusqueda(e.target.value)} />
          </div>
          <select value={filtro} onChange={(e) => setFiltro(e.target.value)}>
            <option value="Todos">Todas las etapas</option>
            <option value="Atrasados">Atrasados</option>
            <option value="Por vencer">Por vencer</option>
            {ETAPAS.map(e => <option key={e} value={e}>{e}</option>)}
            <option value="Cancelado">Cancelado</option>
          </select>
        </div>

        <div className="filtros-etapa">
          {['Todos', 'Atrasados', 'Por vencer', ...ETAPAS, 'Cancelado'].map(estado => (
            <button key={estado}
              className={filtro === estado ? 'filtro-activo' : ''}
              onClick={() => setFiltro(estado)}>
              {estado}
              <span>
                {pedidos.filter(p => coincide(p, estado)).length}
              </span>
            </button>
          ))}
        </div>

        {error && <p className="mensaje-error" role="alert">{error}</p>}

        {cargando ? (
          <div className="estado-vacio">Cargando pedidos...</div>
        ) : filtrados.length === 0 ? (
          <div className="estado-vacio">
            <span>✧</span>
            <h3>No hay vestidos en esta categoría</h3>
            <p>Prueba con otro filtro o registra un nuevo pedido.</p>
            <button className="boton-principal" onClick={() => setModalNuevo(true)}>
              Crear primer pedido
            </button>
          </div>
        ) : (
          <div className="vestidos-grid">
            {filtrados.map(p => (
              <TarjetaVestido key={p.id} pedido={p} abrir={setSeleccionado} />
            ))}
          </div>
        )}
      </section>

      </>)}

      <footer className="footer">
        <span>AtelierFlow</span>
        <span>Hecho para cuidar cada detalle ✧</span>
      </footer>

      {modalNuevo && (
        <FormularioPedido cerrar={() => setModalNuevo(false)} recargar={recargar} />
      )}

      {seleccionado && (
        <DetallePedido pedido={seleccionado}
          cerrar={() => setSeleccionado(null)} recargar={recargar} />
      )}
    </main>
  )
}

createRoot(document.getElementById('root')).render(<App />)
