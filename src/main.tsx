import { useEffect, useState, type FormEvent } from 'react';
import { createRoot } from 'react-dom/client';
import { download, selection } from './export';
import { findTowns, limits, provinceName, provinces, segments, stats, towns, type Execution, type Progress, type Query, type Result } from './model';
import { billing, desktop, readHistory, runSearch, saveBilling, sourceLink, type Billing } from './platform';
import './styles.css';

const segmentName = (key: string) => segments[key as Query['segment']] ?? key;
const scenarios = { normal: 'Normal', escaso: 'Escaso', vacio: 'Vacío', parcial: 'Parcial', fallo: 'Fallo recuperable' };
const labels = { identidad: 'Identidad', actividad: 'Actividad', ubicacion: 'Ubicación', correo: 'Correo', telefono: 'Teléfono', web: 'Web' };
const time = (date: string) => new Date(date).toLocaleString('es-ES');
const geo = (query: Query) => {
  const town = towns.find(item => item.code === query.municipality);
  return [town?.name, provinceName(query.province || town?.code.slice(0, 2) || '')].filter(Boolean).join(' · ');
};

function Settings({ setError, lastRun }: { setError: (error: string) => void; lastRun?: string }) {
  const [status, setStatus] = useState<Billing>();
  const [key, setKey] = useState('');
  const [credits, setCredits] = useState(0);
  const [confirmed, setConfirmed] = useState(false);
  useEffect(() => { void billing().then(setStatus).catch(error => setError(String(error))); }, [setError, lastRun]);
  return <details className="panel settings">
    <summary>Configurar Brave y Ollama</summary>
    <p>{status?.has_key ? 'Clave guardada en Windows.' : 'Sin clave de Brave en Windows.'}</p>
    <p>{status?.confirmed ? status.remaining + ' consultas disponibles para el piloto.' : 'Crédito sin confirmar para el día de hoy (UTC).'}</p>
    <form onSubmit={event => {
      event.preventDefault();
      void saveBilling(key, credits, confirmed).then(value => { setStatus(value); setKey(''); setConfirmed(false); })
        .catch(error => setError(String(error)));
    }}>
      <label>Clave de Brave <input type="password" autoComplete="new-password" value={key} onChange={event => setKey(event.target.value)} placeholder="Dejar vacía para conservar la actual" /></label>
      <label>Consultas disponibles con crédito <input type="number" min="0" max="100000" step="1" required value={credits} onChange={event => setCredits(event.target.valueAsNumber)} /></label>
      <label className="check"><input type="checkbox" checked={confirmed} onChange={event => setConfirmed(event.target.checked)} /> He comprobado el crédito disponible, el prepago de 0 USD y que la recarga automática está desactivada.</label>
      <button>Guardar configuración</button>
    </form>
    <p>Usa Qwen3 4B en Ollama local, en 127.0.0.1:11434.</p>
  </details>;
}

function EvidencePanel({ row, onError }: { row: Result; onError: (error: string) => void }) {
  const { company } = row;
  return <section className="evidence" aria-label="Evidencias de empresa">
    <h3>{company.nombre}</h3>
    {row.reason && <p>{row.reason}</p>}
    <dl>
      <dt>Razón social</dt><dd>{company.razon_social ?? 'Sin dato'}</dd>
      <dt>Actividad</dt><dd>{company.actividad ?? 'Sin dato'}</dd>
      <dt>Correo</dt><dd>{company.correo ?? 'Sin dato'} · Entregabilidad no comprobada</dd>
      <dt>Teléfono</dt><dd>{company.telefono ?? 'Sin dato'}</dd>
      <dt>Web</dt><dd>{company.web ?? 'Sin dato'}</dd>
    </dl>
    <h4>Ubicaciones</h4>
    {company.ubicaciones.length ? <ul>{company.ubicaciones.map(location => <li key={location.id}>
      {location.tipo} · {location.direccion} · {location.municipio}, {location.provincia} · INE {location.codigo_ine} · CP {location.codigo_postal ?? 'Sin dato'}
    </li>)}</ul> : <p>Sin ubicaciones acreditadas en la zona.</p>}
    <h4>Fuentes</h4>
    {company.evidencias.length ? <ul>{company.evidencias.map(item => <li key={item.id}>
      <a href={item.url} target="_blank" rel="noreferrer" onClick={event => {
        event.preventDefault();
        void sourceLink(item.url).catch(error => onError(String(error)));
      }}>{labels[item.campo]}</a> · {time(item.consultada_en)}
      {item.ubicacion_id && <> · {company.ubicaciones.find(location => location.id === item.ubicacion_id)?.direccion}</>}
      <div>{item.detalle}</div>
    </li>)}</ul> : <p>Sin evidencias acreditadas.</p>}
    {row.conflicts.map(conflict => <p key={conflict.field}><strong>{conflict.field}</strong> · {conflict.values.join(' / ')} · {conflict.sources.join(' · ')}</p>)}
  </section>;
}

function Report({ run }: { run: Execution }) {
  const report = stats(run);
  return <details>
    <summary>Informe de la búsqueda</summary>
    <dl>
      <dt>Inicio y cierre</dt><dd>{time(run.started)} · {time(run.ended)}</dd>
      <dt>Segmento y zona</dt><dd>{segmentName(run.query.segment)} · {geo(run.query)}</dd>
      <dt>Duración y límites</dt><dd>{(run.elapsed / 1_000).toFixed(2)} s de {run.limits.seconds} s · {run.limits.searches} consultas por ejecución · {run.limits.pilot} en el piloto</dd>
      <dt>Uso</dt><dd>{run.usage.searches} consultas · {run.usage.pages} lecturas · {run.usage.model} llamadas a Ollama</dd>
      {run.query.mode === 'real' && <><dt>Respuestas de Brave</dt><dd>{run.usage.accepted ?? 0} consultas con respuesta satisfactoria. El panel de Brave refleja el consumo de crédito efectivo.</dd></>}
      <dt>Coste externo</dt><dd>{new Intl.NumberFormat('es-ES', { style: 'currency', currency: run.usage.currency }).format(run.usage.minor / 100)}</dd>
      <dt>Candidaturas</dt><dd>{run.raw} brutas · {report.duplicates} fusionadas · {run.rows.length} únicas</dd>
      <dt>Estados</dt><dd>{report.verificada} verificadas · {report.pendiente} pendientes · {report.descartada} descartadas</dd>
      <dt>Cobertura observada</dt><dd>{report.verificada} de {run.query.goal} solicitadas · faltan {Math.max(0, run.query.goal - report.verificada)}</dd>
      <dt>Parada</dt><dd>{run.reason}</dd>
      <dt>Por segmento</dt><dd>{Object.entries(report.bySegment).map(([key, count]) => segmentName(key) + ' (' + count + ')').join(' · ') || 'Sin resultados'}</dd>
      <dt>Por zona</dt><dd>{Object.entries(report.byZone).map(([key, count]) => key + ' (' + count + ')').join(' · ') || 'Sin resultados'}</dd>
      <dt>Fuentes</dt><dd>{report.sources.size} URL originales acreditadas. Las categorías territoriales y de actividad pueden solaparse.</dd>
    </dl>
    {run.issues.length > 0 && <ul>{run.issues.map(issue => <li key={issue}>{issue}</li>)}</ul>}
  </details>;
}

function App() {
  const [query, setQuery] = useState<Query>({ segment: 'constructoras-edificios', province: '28', municipality: '', goal: 10, mode: 'demo', scenario: 'normal' });
  const [townText, setTownText] = useState('');
  const [history, setHistory] = useState<Execution[]>([]);
  const [loadingHistory, setLoadingHistory] = useState(true);
  const [current, setCurrent] = useState<Execution>();
  const [selected, setSelected] = useState(new Set<string>());
  const [open, setOpen] = useState('');
  const [review, setReview] = useState<ReturnType<typeof selection>>();
  const [progress, setProgress] = useState<Progress>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [exporting, setExporting] = useState(false);
  const match = findTowns(townText, query.province, query.municipality);
  const validation = match.error || (!query.province && !match.town ? 'Elige una provincia o un municipio.' : '')
    || (!Number.isInteger(query.goal) || query.goal < 1 || query.goal > 2147483647 ? 'Indica un objetivo entero positivo de hasta 2147483647.' : '');

  function show(run: Execution, restoreFilters = false) {
    setCurrent(run);
    setSelected(new Set());
    setReview(undefined);
    setOpen('');
    if (restoreFilters) {
      setQuery(run.query);
      setTownText(towns.find(item => item.code === run.query.municipality)?.name ?? '');
    }
  }
  useEffect(() => {
    void readHistory().then(items => { setHistory(items); if (items[0]) show(items[0], true); })
      .catch(reason => setError('No se pudo abrir el historial. ' + String(reason)))
      .finally(() => setLoadingHistory(false));
  }, []);

  async function search(runQuery: Query) {
    setBusy(true);
    setError('');
    setProgress({ stage: 'Preparando búsqueda', raw: 0, verified: 0, searches: 0, pending: 0, discarded: 0 });
    try {
      const run = await runSearch(runQuery, setProgress);
      setHistory(items => [run, ...items]);
      show(run);
    } catch (reason) {
      setError('No se pudo completar la operación. ' + String(reason));
    } finally {
      setBusy(false);
      setProgress(undefined);
    }
  }
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (!validation && !busy && !loadingHistory) void search({ ...query, municipality: match.town?.code ?? '' });
  };
  const count = current ? stats(current) : undefined;
  return <>
    <header><div>BizRadar - Business Radar <span>{desktop ? 'Escritorio' : 'Demo en navegador'}</span></div></header>
    <main>
      <h1>Buscar empresas</h1>
      <p className="muted">Filtra por actividad y ubicación. Revisa la evidencia antes de exportar.</p>
      {error && <p className="notice error" role="alert">{error}</p>}
      <div className="grid">
        <aside>
          <form className="panel" onSubmit={submit}>
            <h2>Filtros</h2>
            <fieldset disabled={busy || loadingHistory}>
              <label>Segmento<select aria-label="Segmento" value={query.segment} onChange={event => setQuery({ ...query, segment: event.target.value as Query['segment'] })}>
                {Object.entries(segments).map(([key, name]) => <option key={key} value={key}>{name}</option>)}
              </select></label>
              <label>Provincia<select aria-label="Provincia" value={query.province} onChange={event => setQuery({ ...query, province: event.target.value })}>
                <option value="">Cualquiera</option>
                {Object.entries(provinces).sort((a, b) => a[1].localeCompare(b[1], 'es')).map(([key, name]) => <option key={key} value={key}>{name}</option>)}
              </select></label>
              <label>Municipio<input value={townText} aria-describedby={validation ? 'validation' : undefined} onChange={event => {
                setTownText(event.target.value);
                setQuery({ ...query, municipality: '' });
              }} placeholder="Cualquiera" /></label>
              {match.suggestions.length > 0 && (!match.town || match.suggestions.length > 1) && <div className="towns">
                {match.suggestions.map(town => <button type="button" key={town.code} onClick={() => {
                  setTownText(town.name);
                  setQuery({ ...query, province: town.code.slice(0, 2), municipality: town.code });
                }}>{town.name} · {provinceName(town.code.slice(0, 2))} · {town.code}</button>)}
              </div>}
              <label>Objetivo<input type="number" min="1" max="2147483647" step="1" required value={Number.isNaN(query.goal) ? '' : query.goal} onChange={event => setQuery({ ...query, goal: event.target.valueAsNumber })} /></label>
              {desktop && <label>Modo<select aria-label="Modo" value={query.mode} onChange={event => setQuery({ ...query, mode: event.target.value as Query['mode'] })}>
                <option value="demo">Datos ficticios</option><option value="real">Brave y Ollama</option>
              </select></label>}
              {query.mode === 'demo' && <label>Escenario<select aria-label="Escenario" value={query.scenario} onChange={event => setQuery({ ...query, scenario: event.target.value as Query['scenario'] })}>
                {Object.entries(scenarios).map(([key, name]) => <option key={key} value={key}>{name}</option>)}
              </select></label>}
              {validation && <p id="validation" className="error" role="status">{validation}</p>}
              <p className="muted small">Máximo {limits.seconds} s y {limits.searches} consultas por búsqueda, y {limits.pilot} consultas en el piloto. Presupuesto externo de 0 €.</p>
              <button className="primary" disabled={!!validation || busy || loadingHistory}>Buscar</button>
            </fieldset>
          </form>
          {desktop && <Settings setError={setError} lastRun={current?.id} />}
          <section className="panel history">
            <h2>Historial</h2>
            {loadingHistory && <p className="muted" role="status">Abriendo historial…</p>}
            {!loadingHistory && !history.length && <p className="muted">Sin búsquedas guardadas.</p>}
            {history.map(run => <button key={run.id} type="button" disabled={busy} aria-current={current?.id === run.id ? 'true' : undefined} onClick={() => {
              show(run, true);
            }}>
              {segmentName(run.query.segment)} · {geo(run.query)}<small>{time(run.started)} · {run.query.mode === 'demo' ? 'Ficticia' : 'Real'}</small>
            </button>)}
          </section>
        </aside>
        <section className="panel results" aria-labelledby="results">
          <h2 id="results">Resultados</h2>
          {progress && <div className="notice" role="status"><progress aria-label="Búsqueda en curso" /> {progress.stage} · {progress.raw} candidatos · {progress.verified} verificadas · {progress.pending} pendientes · {progress.discarded} descartadas · {progress.searches} consultas</div>}
          {!current && !busy && <p className="muted">Configura los filtros e inicia una búsqueda.</p>}
          {current && count && <>
            <p className="muted">{segmentName(current.query.segment)} · {geo(current.query)} · {current.query.mode === 'demo' ? 'Datos ficticios' : 'Fuentes reales'}</p>
            <p className="notice" role="status">{current.reason} {count.verificada} de {current.query.goal} verificadas.</p>
            {current.rows.length > 0 && <div className="table"><table>
              <thead><tr><th>Selección</th><th>Empresa</th><th>Municipio</th><th>Estado</th><th>Evidencia</th></tr></thead>
              <tbody>{current.rows.map(({ company, reason }) => <tr key={company.id}>
                <td><input type="checkbox" aria-label={'Seleccionar ' + company.nombre} disabled={company.estado !== 'verificada' || busy}
                  checked={selected.has(company.id)} onChange={event => {
                    const next = new Set(selected);
                    if (event.target.checked) next.add(company.id); else next.delete(company.id);
                    setSelected(next);
                    setReview(undefined);
                  }} /></td>
                <td>{company.nombre}</td>
                <td>{[...new Set(company.ubicaciones.map(location => location.municipio))].join(' · ') || 'Sin dato'}</td>
                <td><span className={'state ' + company.estado}>{company.estado}</span>{reason && <small>{reason}</small>}</td>
                <td><button type="button" aria-expanded={open === company.id} onClick={() => setOpen(open === company.id ? '' : company.id)}>Ver fuentes</button></td>
              </tr>)}</tbody>
            </table></div>}
            {open && <EvidencePanel row={current.rows.find(row => row.company.id === open)!} onError={setError} />}
            <div className="actions">
              <button disabled={busy} onClick={() => void search(current.query)}>{current.stop === 'fallo' ? 'Reintentar búsqueda' : 'Repetir búsqueda'}</button>
              <button disabled={!selected.size || busy} onClick={() => setReview(selection(current, selected))}>Revisar exportación</button>
            </div>
            {review && <div className="notice">
              <p>{review.empresas.length} verificadas incluidas · {selected.size - review.empresas.length} seleccionadas excluidas · {count.pendiente + count.descartada} registros no exportables en esta búsqueda.</p>
              <div className="actions">{(['xlsx', 'csv', 'json'] as const).map(format => <button key={format} disabled={!review.empresas.length || exporting} onClick={() => {
                setExporting(true);
                void download(review, format, current.query.mode === 'demo').catch(reason => setError(String(reason))).finally(() => setExporting(false));
              }}>{format.toUpperCase()}</button>)}</div>
            </div>}
            <Report run={current} />
          </>}
        </section>
      </div>
    </main>
  </>;
}

createRoot(document.getElementById('root')!).render(<App />);

