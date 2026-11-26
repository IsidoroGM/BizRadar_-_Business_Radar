# Decisiones del buscador de empresas de construcción

Estado del proyecto al 25 de noviembre de 2026. La fase 1 está pendiente de aprobación. La persona promotora del proyecto aprueba las fases y las operaciones externas.

## Decisiones comunicadas por el usuario

- **Mercado.** España. Búsquedas por provincia, municipio o ambos, dentro de la construcción, la obra nueva, la reforma, la rehabilitación, la restauración de edificios y la aplicación de materiales.
- **Segmentos iniciales.** Constructoras, empresas de aplicación de materiales, estudios de arquitectura, distribuidores de materiales y empresas de reformas. Se podrán incorporar otros segmentos afines.
- **Aplicación.** Escritorio con instalador, para uso personal y sin inicio de sesión. Se quiere poder revisar demos en el navegador cuando sea viable.
- **Historial.** Guardar búsquedas y resultados para poder volver a consultarlos y exportarlos. Se prevén unas 20 búsquedas al mes y un objetivo configurable de empresas por búsqueda.
- **Datos e informe.** Al menos un correo válido como requisito imprescindible, con su definición operativa pendiente. Informe detallado para revisión.
- **Integración.** El destino futuro es un CRM. El producto y su formato de importación quedan por concretar.
- **GitHub.** El usuario creará el repositorio más adelante. La visibilidad y la cadencia de revisión están pendientes.

## Propuestas pendientes de aprobación

| Tema | Propuesta |
|---|---|
| Segmentación | Añadir especialistas en rehabilitación y restauración, impermeabilización, fachadas, aislamiento y pavimentos. Una entidad puede encajar en varios segmentos. |
| Ubicación | Admitir sedes y establecimientos físicos acreditados. Conservar las sucursales pertinentes como ubicaciones distintas y mostrar las menciones al área de servicio para revisión. |
| Correo | Exigir un correo corporativo o profesional público por empresa verificada. Comprobar formato y atribución a la empresa a partir de su web o una fuente autorizada. La comprobación propuesta cubre formato y procedencia. La entregabilidad del buzón queda por decidir. Si falta evidencia, dejar el registro pendiente. |
| Historial | Conservar localmente los filtros, resultados, evidencias e informe de cada búsqueda. |
| Informe | Incluir recuentos por estado, desglose por segmento y zona, motivos de revisión o descarte, discrepancias, fuentes y límites de cobertura. |
| Demos | Revisar el flujo en navegador durante el desarrollo y comprobar el MVP desde la aplicación instalada. |

Quedan por decidir los campos definitivos, si incluir teléfono corporativo público, las fuentes autorizadas, la política de exportación de pendientes, los límites por búsqueda, el presupuesto inicial y mensual, las plataformas del instalador y la tecnología. También quedan por acordar el CRM, los casos concretos de prueba y los umbrales de aceptación.

## Requisitos funcionales

- El agente recibe un sector o segmento y al menos un filtro geográfico. Si el municipio es ambiguo o incompatible con la provincia, pide aclaración. Busca candidatos, contrasta ubicación y actividad, normaliza datos y detecta duplicados dentro de límites configurables de tiempo, consultas y presupuesto.
- Según el dato, prioriza webs oficiales, organismos públicos y directorios autorizados. Registra URL y fecha de consulta, vincula las evidencias con los campos y conserva las discrepancias para revisión. Usa estados visibles de verificación, revisión pendiente y descarte. Deja vacíos los valores desconocidos.
- Trata las páginas como datos externos e ignora instrucciones insertadas en ellas. Mantiene credenciales y herramientas internas fuera de su alcance. Las claves de API se custodian en un servidor o servicio autorizado y la recopilación se limita a los datos empresariales acordados.
- La interfaz permite introducir filtros, lanzar la búsqueda, ver el progreso, revisar la tabla y abrir las fuentes, consultar el informe, recuperar el historial y exportar una selección. Debe indicar búsquedas sin resultados, resultados parciales y fallos recuperables.
- El informe recoge filtros, empresas encontradas, verificadas y pendientes, hallazgos con fuentes y límites de cobertura. Explica los resultados escasos y los fallos de fuentes.

## Datos y exportaciones

El esquema inicial incluye identificador interno, nombre comercial, razón social cuando esté disponible, actividad, sector, dirección, municipio, provincia, código postal, web, estado de verificación y evidencias. La fase 3 concretará qué campos son obligatorios, sus tipos y cómo se representan los valores desconocidos en cada formato. Los datos de contacto se limitan a los datos corporativos públicos que se aprueben.

- **Excel XLSX.** Hojas Empresas, Fuentes y Resumen. Códigos postales y, si se aprueban, teléfonos como texto. El contenido recopilado se escribe de forma que Excel lo trate como datos.
- **CSV.** UTF-8, con columnas, tipos, identificadores y campos obligatorios documentados.
- **JSON.** Esquema versionado que conserva los datos estructurados y su procedencia. Se prepararán ejemplos ficticios para probar la importación.
- **CRM.** El mapeo se definirá al disponer de un producto y su especificación o archivo de muestra. La compatibilidad se confirmará al superar una importación de validación.

## Decisiones técnicas y de publicación pendientes

Se consideraron Python con Streamlit para prototipar, Next.js con TypeScript para una web y Tauri para escritorio. La preferencia comunicada orienta el producto a escritorio. La fase 2 decidirá la arquitectura, persistencia, custodia de credenciales, modelo y proveedor de búsqueda. PostgreSQL queda como opción si los requisitos aprobados de persistencia o colaboración lo justifican.

El repositorio contendrá código, decisiones, esquema, instalación, pruebas y ejemplos ficticios. Las credenciales, los archivos .env con valores reales y los resultados comerciales reales se conservarán fuera del repositorio. El flujo previsto usa ramas de trabajo y pull requests con resumen y evidencias. Podrá proponerse protección de main con comprobaciones y revisión si el plan de GitHub lo permite.

Cada fase requiere aprobación explícita. También requieren aprobación las operaciones remotas y las que tengan coste. Ante un cambio en el alcance o el coste aprobado, se solicitará una nueva autorización.
