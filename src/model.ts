import municipalities from '../datos/municipios.json';
import provinces from '../datos/provincias.json';
import segments from '../datos/segmentos.json';

export { provinces, segments };
export type Segment = keyof typeof segments;
export type Municipality = { code: string; name: string };
export const towns: Municipality[] = municipalities.map(([code, name]) => ({ code, name }));
export const provinceName = (code: string) => (provinces as Record<string, string>)[code] || code;

export type Scenario = 'normal' | 'escaso' | 'vacio' | 'parcial' | 'fallo';
export type Query = {
  segment: Segment;
  province: string;
  municipality: string;
  goal: number;
  mode: 'demo' | 'real';
  scenario: Scenario;
};
export type Location = {
  id: string; tipo: 'sede' | 'establecimiento' | 'sucursal'; direccion: string;
  municipio: string; provincia: string; codigo_ine: string; codigo_postal: string | null;
};
export type Evidence = {
  id: string; ubicacion_id: string | null;
  campo: 'identidad' | 'actividad' | 'ubicacion' | 'correo' | 'telefono' | 'web';
  url: string; consultada_en: string; detalle: string;
};
export type Company = {
  id: string; nombre: string; razon_social: string | null; actividad: string | null;
  segmentos: string[]; correo: string | null; telefono: string | null; web: string | null;
  estado: 'verificada' | 'pendiente' | 'descartada';
  ubicaciones: Location[]; evidencias: Evidence[];
};
export type Result = {
  company: Company; reason: string;
  conflicts: { field: string; values: string[]; sources: string[] }[];
};
export type Verified = Company & { estado: 'verificada'; correo: string; actividad: string };
export type Execution = {
  id: string; query: Query; started: string; ended: string; elapsed: number;
  reason: string; stop: 'objetivo' | 'escasez' | 'limite' | 'fallo';
  issues: string[]; rows: Result[]; raw: number;
  usage: { searches: number; accepted?: number; pages: number; model: number; currency: string; minor: number };
  limits: { seconds: number; searches: number; pilot: number };
};
export type Progress = { stage: string; raw: number; verified: number; searches: number; pending: number; discarded: number };

export const limits = { seconds: 120, searches: 8, pilot: 32 };
export const normalize = (value: string) => value.normalize('NFD').replace(/\p{M}/gu, '')
  .toLocaleLowerCase('es').replace(/[^a-z0-9]+/g, ' ').trim();
const variants = (name: string) => {
  const [base, article] = name.split(',').map(part => part.trim());
  return [...new Set([
    name,
    ...base.split('/').map(part => part.trim()),
    ...(article ? [article + ' ' + base] : []),
  ].map(normalize))];
};
const aliases = towns.map(town => ({ town, names: variants(town.name) }));

export function findTowns(input: string, province: string, confirmed: string) {
  const search = normalize(input);
  const exact = search ? aliases.filter(({ names }) => names.includes(search)).map(({ town }) => town) : [];
  const matchesProvince = (town: Municipality) => !province || town.code.startsWith(province);
  const candidates = exact.filter(matchesProvince);
  const chosen = confirmed ? towns.find(town => town.code === confirmed) : undefined;
  const suggestions = search && !exact.length
    ? aliases.filter(({ names, town }) => matchesProvince(town) && names.some(name => name.startsWith(search)))
      .slice(0, 12).map(({ town }) => town)
    : candidates;
  if (!input.trim()) return { town: undefined, error: '', suggestions: [] };
  if (chosen && exact.includes(chosen) && matchesProvince(chosen)) return { town: chosen, error: '', suggestions };
  if (chosen && !matchesProvince(chosen) || exact.length && !candidates.length) {
    return { town: undefined, error: 'El municipio y la provincia son incompatibles. Corrige uno de los filtros.', suggestions: exact };
  }
  if (candidates.length === 1) return { town: candidates[0], error: '', suggestions };
  return {
    town: undefined, suggestions,
    error: candidates.length > 1 ? 'Hay varios municipios con ese nombre. Elige su provincia.' : 'Selecciona un municipio del catálogo del INE.',
  };
}

export function stats(run: Execution) {
  const counts = { verificada: 0, pendiente: 0, descartada: 0 };
  const byZone: Record<string, number> = {};
  const bySegment: Record<string, number> = {};
  const sources = new Set<string>();
  for (const { company } of run.rows) {
    counts[company.estado]++;
    for (const zone of new Set(company.ubicaciones.map(location => location.municipio + ' · ' + location.provincia))) {
      byZone[zone] = (byZone[zone] ?? 0) + 1;
    }
    for (const segment of new Set(company.segmentos)) bySegment[segment] = (bySegment[segment] ?? 0) + 1;
    for (const evidence of company.evidencias) sources.add(evidence.url);
  }
  return { ...counts, byZone, bySegment, sources, duplicates: run.raw - run.rows.length };
}

