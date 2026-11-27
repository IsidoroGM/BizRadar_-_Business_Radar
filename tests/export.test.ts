import assert from 'node:assert/strict';
import { test } from 'node:test';
import ExcelJS from 'exceljs';
import Ajv2020 from 'ajv/dist/2020.js';
import addFormats from 'ajv-formats';
import { parse } from 'csv-parse/sync';
import schema from '../exportacion.schema.json';
import example from '../ejemplos/seleccion.json';
import { csv, selection, xlsx } from '../src/export';
import { findTowns, stats, towns, type Company, type Execution } from '../src/model';
import { runDemo } from '../src/demo';

test('catálogo INE, homónimos y combinación incompatible', () => {
  assert.equal(towns.length, 8132);
  assert.equal(new Set(towns.map(item => item.code)).size, 8132);
  assert.equal(findTowns('valladolid', '', '').town?.code, '47186');
  assert.equal(findTowns('Palamós i Sant Joan', '', '').town?.code, '17118');
  const result = findTowns('Cabanes', '', '');
  assert.match(result.error, /varios municipios/);
  assert.deepEqual(result.suggestions.map(town => town.code), ['12033', '17030']);
  assert.equal(findTowns('Cabanes', '17', '').town?.code, '17030');
  assert.match(findTowns('Cabanes', '28', '17030').error, /incompatibles/);
  assert.match(findTowns('Cabanes', '12', '17030').error, /incompatibles/);
});

test('escenarios ficticios concilian candidatos, estados y objetivo', async () => {
  const base = { segment: 'constructoras-edificios', province: '28', municipality: '', mode: 'demo' } as const;
  const scenarios = [
    ['normal', 10, 'objetivo', 10],
    ['escaso', 3, 'escasez', 1],
    ['vacio', 3, 'escasez', 0],
    ['parcial', 3, 'fallo', 1],
    ['fallo', 3, 'fallo', 0],
  ] as const;
  await Promise.all(scenarios.map(async ([scenario, goal, stop, expected]) => {
    const stages: string[] = [];
    const run = await runDemo({ ...base, scenario, goal }, progress => stages.push(progress.stage));
    const report = stats(run);
    assert.equal(report.verificada, expected);
    assert.equal(report.verificada + report.pendiente + report.descartada, run.rows.length);
    assert.equal(run.raw, run.rows.length + report.duplicates);
    assert.equal(run.stop, stop);
    assert.equal(run.usage.searches, 0);
    assert.equal(stages.at(-1), 'Guardando ejecución e informe');
  }));
});

test('JSON, CSV y XLSX tienen la misma selección, ubicaciones y evidencias', async () => {
  const company = structuredClone(example.empresas[0]) as Company;
  company.actividad = '  =1+1\nConstrucción con "materiales"';
  company.razon_social = "'Linde";
  company.ubicaciones[0].codigo_postal = '01005';
  const run = { id: 'bus-42', rows: [
    { company }, { company: { ...company, id: 'pendiente', estado: 'pendiente' } },
  ] } as Execution;
  const ids = new Set([company.id, 'pendiente']);
  const data = selection(run, ids, new Date('2026-11-27T10:30:00Z'));
  assert.equal(selection(run, new Set(['pendiente'])).empresas.length, 0);
  const validator = new Ajv2020({ strict: false });
  addFormats(validator);
  const validate = validator.compile(schema);
  assert.ok(validate(JSON.parse(JSON.stringify(data))), JSON.stringify(validate.errors));

  const encoded = csv(data);
  assert.equal(encoded.charCodeAt(0), 'v'.charCodeAt(0));
  assert.ok(encoded.endsWith('\r\n'));
  const [row, ...rest] = parse(encoded, { columns: true, record_delimiter: '\r\n' });
  assert.equal(rest.length, 0);
  assert.equal(row.version, data.version);
  assert.equal(row.busqueda_id, data.busqueda_id);
  assert.equal(row.exportado_en, data.exportado_en);
  for (const key of ['id', 'nombre', 'correo', 'web', 'estado'] as const) assert.equal(row[key], company[key]);
  for (const key of ['telefono', 'actividad', 'razon_social'] as const) assert.equal(row[key].slice(1), company[key]);
  for (const key of ['segmentos', 'ubicaciones', 'evidencias'] as const) assert.deepEqual(JSON.parse(row[key]), company[key]);

  const workbook = new ExcelJS.Workbook();
  await workbook.xlsx.load(await xlsx(data, true) as never);
  assert.deepEqual(workbook.worksheets.map(sheet => sheet.name), ['Empresas', 'Fuentes', 'Resumen']);
  const [companies, sources, summary] = workbook.worksheets;
  assert.equal(companies.rowCount, 2);
  const values = Object.fromEntries((companies.getRow(1).values as string[]).slice(1).map((heading, index) => [heading, companies.getRow(2).getCell(index + 1).value]));
  for (const key of ['id', 'nombre', 'razon_social', 'actividad', 'correo', 'telefono', 'web', 'estado'] as const) assert.equal(values[key], company[key]);
  for (const key of ['segmentos', 'ubicaciones'] as const) assert.deepEqual(JSON.parse(String(values[key])), company[key]);
  assert.equal(values.codigo_postal, '01005');
  assert.equal(values.codigo_ine, company.ubicaciones[0].codigo_ine);
  assert.equal(sources.rowCount, company.evidencias.length + 1);
  for (const [index, item] of company.evidencias.entries()) {
    const row = sources.getRow(index + 2);
    assert.deepEqual(Array.from({ length: 7 }, (_, i) => row.getCell(i + 1).value),
      [company.id, item.id, item.ubicacion_id, item.campo, item.url, item.consultada_en, item.detalle]);
  }
  assert.deepEqual([2, 3, 4, 5].map(i => summary.getRow(i).getCell(2).value), [data.version, data.busqueda_id, data.exportado_en, 1]);
  for (const sheet of [companies, sources]) sheet.eachRow(row => row.eachCell(cell => assert.notEqual(cell.type, ExcelJS.ValueType.Formula)));
});

