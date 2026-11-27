import example from '../ejemplos/seleccion.json';
import { limits, provinceName, segments, towns, type Company, type Execution, type Progress, type Query, type Result } from './model';

export async function runDemo(query: Query, update: (progress: Progress) => void): Promise<Execution> {
  const started = new Date();
  const timer = performance.now();
  const scope = towns.filter(town => query.municipality ? town.code === query.municipality : town.code.startsWith(query.province));
  const town = scope.find(item => item.name === provinceName(query.province)) ?? scope[0];
  const rows: Result[] = [];
  let raw = 0;
  let verified = 0;
  const progress = async (stage: string) => {
    update({ stage, raw, verified, searches: 0, pending: rows.filter(row => row.company.estado === 'pendiente').length, discarded: rows.filter(row => row.company.estado === 'descartada').length });
    await new Promise(resolve => setTimeout(resolve, 220));
  };
  const codes = ['normal', 'escaso', 'parcial'];
  await progress('Descubriendo candidatos ficticios');
  const target = Math.min(query.goal, query.scenario === 'normal' ? 12 : 1);
  if (codes.includes(query.scenario)) {
    raw = target + (query.scenario === 'parcial' || target === query.goal ? 0 : 3);
    await progress('Contrastando actividad, ubicación y correo');
    for (let index = 0; index < raw; index++) {
      const state = index < target ? 'verificada' : index === raw - 1 ? 'descartada' : 'pendiente';
      const template = structuredClone(example.empresas[0]) as Company;
      const id = 'demo-' + query.segment + '-' + town.code + '-' + index;
      const municipalities = [town, scope.find(item => item.code === '28065') ?? town];
      const locations = template.ubicaciones.map((location, i) => ({
        ...location, id: id + '-' + location.id, municipio: municipalities[i].name,
        provincia: provinceName(municipalities[i].code.slice(0, 2)), codigo_ine: municipalities[i].code,
        codigo_postal: i === 0 ? ({ '28079': '28001', '47186': '47001', '17030': '17761' } as Record<string, string>)[town.code] ?? null : null,
      }));
      const company: Company = {
        ...template, id, estado: state, segmentos: [query.segment], 
        nombre: segments[query.segment] + ' Linde ' + (index + 1) + ' (ficticia)',
        actividad: segments[query.segment] + ' · actividad de ejemplo',
        ubicaciones: state === 'descartada' ? [] : locations,
        correo: state === 'verificada' ? 'contacto@linde' + (index + 1) + '.example' : null,
        web: 'https://linde' + (index + 1) + '.example',
        evidencias: template.evidencias
          .filter(item => (state === 'verificada' || item.campo !== 'correo') && (state !== 'descartada' || item.campo !== 'ubicacion'))
          .map(item => ({
            ...item, id: id + '-' + item.id, consultada_en: started.toISOString(),
            ubicacion_id: item.ubicacion_id && id + '-' + item.ubicacion_id,
            url: item.url.replace('obra-linde.example', 'linde' + (index + 1) + '.example'),
          })),
      };
      const reason = state === 'pendiente' ? 'Falta un correo profesional público atribuible.'
        : state === 'descartada' ? 'La fuente ficticia solo acredita un área de servicio.' : '';
      rows.push({ company, reason, conflicts: [] });
      if (state === 'verificada') verified++;
    }
  }
  await progress('Guardando ejecución e informe');
  const failed = query.scenario === 'fallo' || query.scenario === 'parcial';
  const goalReached = verified >= query.goal && !failed;
  return {
    id: crypto.randomUUID(), query, started: started.toISOString(), ended: new Date().toISOString(),
    elapsed: Math.round(performance.now() - timer), raw, rows, limits,
    usage: { searches: 0, pages: 0, model: 0, currency: 'EUR', minor: 0 },
    stop: failed ? 'fallo' : goalReached ? 'objetivo' : 'escasez',
    reason: failed ? (rows.length ? 'Resultado parcial. Una fuente ficticia dejó de responder.' : 'Fallo recuperable. La fuente ficticia no respondió.')
      : goalReached ? 'Objetivo alcanzado.' : (rows.length ? 'Fuentes ficticias agotadas. Cobertura inferior al objetivo.' : 'Sin resultados. Las fuentes ficticias no devolvieron candidatos.'),
    issues: failed ? ['Incidencia simulada durante la consulta de fuentes.'] : [],
  };
}

