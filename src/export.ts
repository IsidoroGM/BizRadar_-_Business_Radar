import type { Execution, Verified } from './model';
import { desktop, saveDesktopExport } from './platform';

export type Selection = ReturnType<typeof selection>;
export const columns = ['id', 'nombre', 'razon_social', 'actividad', 'segmentos', 'correo', 'telefono', 'web', 'estado', 'ubicaciones', 'evidencias'] as const;
const metadata = ['version', 'busqueda_id', 'exportado_en'] as const;
const external = new Set<string>(['nombre', 'razon_social', 'actividad', 'correo', 'telefono', 'web']);
const dangerous = /^(?:['\t\r\n]|[\s\p{Cc}\p{Cf}]*[=+@-])/u;

export function selection(run: Execution, ids: ReadonlySet<string>, date = new Date()) {
  const companies = run.rows.filter(item => ids.has(item.company.id) && item.company.estado === 'verificada')
    .map(item => item.company as Verified);
  return { version: '1.0.0', busqueda_id: run.id, exportado_en: date.toISOString(), empresas: companies };
}

const encodeCell = (value: string) => '"' + value.replaceAll('"', '""') + '"';

export function csv(data: Selection) {
  const rows = [[...metadata, ...columns].join(',')];
  for (const company of data.empresas) {
    const values = [...metadata.map(key => data[key]), ...columns.map(key => {
      const item = company[key];
      if (item === null) return '';
      if (Array.isArray(item)) return JSON.stringify(item);
      return external.has(key) && dangerous.test(item) ? "'" + item : item;
    })];
    rows.push(values.map(encodeCell).join(','));
  }
  return rows.join('\r\n') + '\r\n';
}

export async function xlsx(data: Selection, fictitious: boolean) {
  const { default: ExcelJS } = await import('exceljs');
  const workbook = new ExcelJS.Workbook();
  const companies = workbook.addWorksheet('Empresas');
  const sources = workbook.addWorksheet('Fuentes');
  const summary = workbook.addWorksheet('Resumen');
  const companyFields = columns.filter(key => key !== 'evidencias');
  const locationFields = ['direccion', 'municipio', 'provincia', 'codigo_ine', 'codigo_postal'] as const;
  const evidenceFields = ['id', 'ubicacion_id', 'campo', 'url', 'consultada_en', 'detalle'] as const;
  companies.addRow([...companyFields, ...locationFields]);
  sources.addRow(['empresa_id', ...evidenceFields]);
  summary.addRow(['campo', 'valor']);
  for (const key of metadata) summary.addRow([key, data[key]]);
  summary.addRow(['empresas_exportadas', data.empresas.length]);
  summary.addRow(['datos_ficticios', fictitious ? 'Sí' : 'No']);
  for (const company of data.empresas) {
    companies.addRow([
      ...companyFields.map(key => Array.isArray(company[key]) ? JSON.stringify(company[key]) : company[key]),
      ...locationFields.map(key => company.ubicaciones[0][key]),
    ]);
    for (const item of company.evidencias) sources.addRow([company.id, ...evidenceFields.map(key => item[key])]);
  }
  for (const sheet of workbook.worksheets) {
    sheet.views = [{ state: 'frozen', ySplit: 1 }];
    sheet.getRow(1).font = { bold: true, color: { argb: 'FFFFFFFF' } };
    sheet.getRow(1).fill = { type: 'pattern', pattern: 'solid', fgColor: { argb: 'FF215940' } };
    sheet.columns.forEach((column, index) => {
      const heading = String(sheet.getRow(1).getCell(index + 1).value);
      column.width = ({ nombre: 34, detalle: 62, ubicaciones: 45, url: 42, actividad: 38, valor: 38 } as Record<string, number>)[heading] ?? 23;
    });
  }
  return new Uint8Array(await workbook.xlsx.writeBuffer());
}

export async function download(data: Selection, format: 'json' | 'csv' | 'xlsx', fictitious: boolean) {
  if (!data.empresas.length) throw new Error('Selecciona al menos una empresa verificada.');
  const payload = format === 'json' ? JSON.stringify(data, null, 2) + '\n'
    : format === 'csv' ? csv(data) : await xlsx(data, fictitious);
  if (desktop) return saveDesktopExport(data.busqueda_id, format, payload);
  const type = { json: 'application/json', csv: 'text/csv;charset=utf-8', xlsx: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet' }[format];
  const blob = new Blob([payload], { type });
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = 'empresas-' + data.busqueda_id + '.' + format;
  document.body.append(link);
  link.click();
  link.remove();
  setTimeout(() => URL.revokeObjectURL(url), 30_000);
  return true;
}

