import { useCallback, useEffect, useRef, useState } from 'react'

export async function pedir(ruta, cuerpo) {
  const r = await fetch(ruta, cuerpo && {
    method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(cuerpo)
  })
  const datos = await r.json().catch(() => ({}))
  if (!r.ok) throw new Error(datos.error || 'No se pudo completar la operación')
  return datos
}

export function useLista(ruta) {
  const [lista, setLista] = useState([])
  const [error, setError] = useState('')
  const [cargando, setCargando] = useState(true)
  const recargar = useCallback(async () => {
    try { setLista(await pedir(ruta)); setError('') }
    catch (e) { setError(e.message) }
    finally { setCargando(false) }
  }, [ruta])
  useEffect(() => { recargar() }, [recargar])
  return { lista, error, cargando, recargar }
}

// Ejecuta una acción de la API y guarda el estado de envío y el error
export function useAccion(despues) {
  const [error, setError] = useState('')
  const [ocupado, setOcupado] = useState(false)
  const hacer = async (ruta, cuerpo) => {
    setOcupado(true); setError('')
    try { await pedir(ruta, cuerpo); await despues(); return true }
    catch (e) { setError(e.message); return false }
    finally { setOcupado(false) }
  }
  return { error, ocupado, hacer }
}

export function Modal({ titulo, cerrar, grande, children }) {
  const salir = useRef(cerrar)
  salir.current = cerrar
  useEffect(() => {
    const tecla = (e) => { if (e.key === 'Escape') salir.current() }
    document.addEventListener('keydown', tecla)
    document.body.style.overflow = 'hidden'
    return () => {
      document.removeEventListener('keydown', tecla)
      document.body.style.overflow = ''
    }
  }, [])
  return (
    <div className="modal-fondo" onMouseDown={(e) => e.target === e.currentTarget && cerrar()}>
      <div className={'modal' + (grande ? ' modal-grande' : '')} role="dialog" aria-modal="true" aria-label={titulo}>
        <button type="button" className="modal-cerrar" onClick={cerrar} aria-label="Cerrar">×</button>
        {children}
      </div>
    </div>
  )
}

export function Campo({ etiqueta, ancho, children }) {
  return <label className={'campo' + (ancho ? ' ancho' : '')}><span>{etiqueta}</span>{children}</label>
}

export function Vacio({ children }) {
  return <div className="vacio">✧<p>{children}</p></div>
}

export function Chips({ opciones, activa, elegir, contar }) {
  return (
    <div className="chips">
      {opciones.map(([valor, texto]) => (
        <button type="button" key={valor} className={activa === valor ? 'activo' : ''} onClick={() => elegir(valor)}>
          {texto}{contar && <span>{contar(valor)}</span>}
        </button>
      ))}
    </div>
  )
}

export function Encabezado({ sobre, titulo, texto, children }) {
  return (
    <div className="encabezado">
      <div>{sobre && <small className="sobre">{sobre}</small>}<h2>{titulo}</h2><p>{texto}</p></div>
      {children}
    </div>
  )
}

export function FormularioModal({ titulo, ruta, inicial, preparar, cerrar, recargar, children }) {
  const [d, setD] = useState(inicial)
  const { error, ocupado, hacer } = useAccion(recargar)
  const campo = (k) => ({ value: d[k], onChange: (e) => setD({ ...d, [k]: e.target.value }) })
  const enviar = async (e) => {
    e.preventDefault()
    if (await hacer(ruta, preparar ? preparar(d) : d)) cerrar()
  }
  return (
    <Modal titulo={titulo} cerrar={cerrar}>
      <h2>{titulo}</h2>
      <form className="formulario" onSubmit={enviar}>
        {children(campo)}
        {error && <p className="error ancho" role="alert">{error}</p>}
        <div className="botones ancho">
          <button type="button" className="boton secundario" onClick={cerrar}>Cerrar</button>
          <button className="boton" disabled={ocupado}>{ocupado ? 'Guardando…' : 'Guardar'}</button>
        </div>
      </form>
    </Modal>
  )
}

const nivel = (m) => (m.stock - m.reservado <= 0 ? 'agotado' : m.bajo ? 'bajo' : 'disponible')
const NIVEL = { disponible: 'Disponible', bajo: 'Stock bajo', agotado: 'Agotado' }

function Material({ m, abiertos, recargar }) {
  const [cantidad, setCantidad] = useState('')
  const [pedido, setPedido] = useState('')
  const [mover, setMover] = useState(false)
  const { error, ocupado, hacer } = useAccion(recargar)
  const n = Number(cantidad)
  const valido = Number.isInteger(n) && n > 0 && !ocupado
  const elegido = abiertos.some((p) => String(p.id) === pedido)
  const ejecutar = async (ruta, cuerpo) => { if (await hacer(ruta, cuerpo)) setCantidad('') }
  const base = `/api/materiales/${m.id}`
  const estado = nivel(m)
  return (
    <article className={'tarjeta material ' + estado}>
      <div className="fila-entre"><h3>{m.nombre}</h3><span className={'insignia ' + estado}>{NIVEL[estado]}</span></div>
      <p className="suave">Se mide en {m.unidad} · mínimo {m.minimo}</p>
      <div className="cifras">
        <div><small>Stock</small><strong>{m.stock}</strong></div>
        <div><small>Reservado</small><strong>{m.reservado}</strong></div>
        <div><small>Disponible</small><strong>{m.stock - m.reservado}</strong></div>
      </div>
      {estado !== 'disponible' && <p className="aviso-reponer">Necesita reposición</p>}
      {m.reservas.length > 0 && (
        <p className="suave">{m.reservas.map((r) => `Pedido #${r.pedido_id}: ${r.cantidad}`).join(' · ')}</p>
      )}
      <button type="button" className="boton secundario" onClick={() => setMover(true)}>Mover stock</button>
      {mover && (<Modal titulo={'Mover ' + m.nombre} cerrar={() => setMover(false)}>
      <h2>{m.nombre}</h2>
      <p className="suave">Disponible: {m.stock - m.reservado} {m.unidad}</p>
      <div className="formulario">
        <Campo etiqueta="Cantidad">
          <input type="number" min="1" step="1" value={cantidad} onChange={(e) => setCantidad(e.target.value)} />
        </Campo>
        <Campo etiqueta="Pedido">
          <select value={pedido} onChange={(e) => setPedido(e.target.value)}>
            <option value="">Elegir pedido</option>
            {abiertos.map((p) => <option key={p.id} value={String(p.id)}>#{p.id} {p.clienta}</option>)}
          </select>
        </Campo>
      </div>
      <div className="botones">
        <button type="button" className="boton" disabled={!valido} onClick={() => ejecutar(base + '/ingresar', { cantidad: n })}>Ingresar</button>
        {[['reservar', 'Reservar'], ['consumir', 'Consumir'], ['liberar', 'Liberar']].map(([accion, texto]) => (
          <button type="button" key={accion} className="boton secundario" disabled={!valido || !elegido}
            onClick={() => ejecutar(base + '/reserva', { pedido_id: Number(pedido), accion, cantidad: n })}>{texto}</button>
        ))}
      </div>
      {error && <p className="error" role="alert">{error}</p>}
      </Modal>)}
    </article>
  )
}

export function Inventario({ pedidos }) {
  const { lista, error, cargando, recargar } = useLista('/api/materiales')
  const [texto, setTexto] = useState('')
  const [filtro, setFiltro] = useState('todos')
  const [nuevo, setNuevo] = useState(false)
  const abiertos = pedidos.filter((p) => !['Terminado', 'Entregado', 'Cancelado'].includes(p.estado))
  const coincide = (m, f) => f === 'todos' || nivel(m) === f
  const visibles = lista.filter((m) => coincide(m, filtro) && m.nombre.toLowerCase().includes(texto.toLowerCase()))
  return (
    <section>
      <Encabezado titulo="Inventario de materiales" texto="Telas, encajes y accesorios del atelier.">
        <button type="button" className="boton" onClick={() => setNuevo(true)}>+ Nuevo material</button>
      </Encabezado>
      <input className="buscador" type="search" placeholder="Buscar material…" aria-label="Buscar material"
        value={texto} onChange={(e) => setTexto(e.target.value)} />
      <Chips opciones={[['todos', 'Todos'], ...Object.entries(NIVEL)]} activa={filtro} elegir={setFiltro}
        contar={(f) => lista.filter((m) => coincide(m, f)).length} />
      {error && <p className="error" role="alert">{error}</p>}
      {cargando ? <Vacio>Cargando…</Vacio> : visibles.length === 0 ? <Vacio>No hay materiales para mostrar.</Vacio> : (
        <div className="rejilla">{visibles.map((m) => <Material key={m.id} m={m} abiertos={abiertos} recargar={recargar} />)}</div>
      )}
      {nuevo && (
        <FormularioModal titulo="Nuevo material" ruta="/api/materiales" inicial={{ nombre: '', unidad: 'cm', minimo: '' }}
          preparar={(d) => ({ ...d, minimo: Number(d.minimo) })} cerrar={() => setNuevo(false)} recargar={recargar}>
          {(campo) => (<>
            <Campo etiqueta="Nombre del material" ancho><input required autoFocus {...campo('nombre')} /></Campo>
            <Campo etiqueta="Unidad">
              <select {...campo('unidad')}><option value="cm">cm</option><option value="unidades">unidades</option></select>
            </Campo>
            <Campo etiqueta="Stock mínimo"><input required type="number" min="0" step="1" {...campo('minimo')} /></Campo>
          </>)}
        </FormularioModal>
      )}
    </section>
  )
}

function Foto({ m }) {
  const [falla, setFalla] = useState(false)
  if (!m.foto || falla) return <div className="foto sin-foto">✧</div>
  return <img className="foto" src={m.foto} alt={m.nombre} onError={() => setFalla(true)} />
}

export function Catalogo({ puedeCrear }) {
  const { lista, error, cargando, recargar } = useLista('/api/modelos')
  const [texto, setTexto] = useState('')
  const [tipo, setTipo] = useState('')
  const [nuevo, setNuevo] = useState(false)
  const tipos = [...new Set(lista.map((m) => m.tipo))]
  const visibles = lista.filter((m) => (!tipo || m.tipo === tipo) &&
    `${m.nombre} ${m.tipo} ${m.tela}`.toLowerCase().includes(texto.toLowerCase()))
  return (
    <section>
      <Encabezado titulo="Catálogo de vestidos" texto="Modelos que inspiran cada encargo.">
        {puedeCrear && <button type="button" className="boton" onClick={() => setNuevo(true)}>+ Nuevo modelo</button>}
      </Encabezado>
      <input className="buscador" type="search" placeholder="Buscar modelo o tela…" aria-label="Buscar modelo"
        value={texto} onChange={(e) => setTexto(e.target.value)} />
      <Chips opciones={[['', 'Todos'], ...tipos.map((t) => [t, t])]} activa={tipo} elegir={setTipo} />
      {error && <p className="error" role="alert">{error}</p>}
      {cargando ? <Vacio>Cargando…</Vacio> : visibles.length === 0 ? <Vacio>No hay modelos para mostrar.</Vacio> : (
        <div className="rejilla">
          {visibles.map((m) => (
            <article className="tarjeta modelo" key={m.id}>
              <Foto m={m} />
              <small className="sobre">{m.tipo}</small>
              <h3>{m.nombre}</h3>
              <p className="suave">{m.tela}</p>
            </article>
          ))}
        </div>
      )}
      {nuevo && (
        <FormularioModal titulo="Nuevo modelo" ruta="/api/modelos" inicial={{ nombre: '', tipo: '', tela: '', foto: '' }}
          cerrar={() => setNuevo(false)} recargar={recargar}>
          {(campo) => (<>
            <Campo etiqueta="Nombre del modelo" ancho><input required autoFocus {...campo('nombre')} /></Campo>
            <Campo etiqueta="Categoría"><input required {...campo('tipo')} /></Campo>
            <Campo etiqueta="Tela"><input required {...campo('tela')} /></Campo>
            <Campo etiqueta="Enlace de la foto (opcional)" ancho><input type="url" {...campo('foto')} /></Campo>
          </>)}
        </FormularioModal>
      )}
    </section>
  )
}