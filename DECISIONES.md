# Decisiones del buscador de empresas de construcción

Estado del proyecto al 27 de noviembre de 2026. La fase 1 se cerró el 26 de noviembre de 2026 con las decisiones delegadas por el usuario. La fase 2 se cerró el 26 de noviembre de 2026 con las decisiones delegadas por el usuario. La fase 3 se entregó el 27 de noviembre de 2026. El boceto queda pendiente de revisión antes de implementar. La persona promotora del proyecto aprueba las fases y las operaciones externas.

## Decisiones comunicadas por el usuario

- **Mercado.** España. Búsquedas por provincia, municipio o ambos, dentro de la construcción, la obra nueva, la reforma, la rehabilitación, la restauración de edificios y la aplicación de materiales.
- **Segmentos iniciales.** Constructoras, empresas de aplicación de materiales, estudios de arquitectura, distribuidores de materiales y empresas de reformas. Se podrán incorporar otros segmentos afines.
- **Aplicación.** Escritorio con instalador, para uso personal y sin inicio de sesión. Se quiere poder revisar demos en el navegador cuando sea viable.
- **Historial.** Guardar búsquedas y resultados para poder volver a consultarlos y exportarlos. Se prevén unas 20 búsquedas al mes y un objetivo configurable de empresas por búsqueda.
- **Datos e informe.** Al menos un correo válido como requisito imprescindible, con su definición operativa pendiente. Informe detallado para revisión.
- **Integración.** El destino futuro es un CRM. El producto y su formato de importación quedan por concretar.
- **GitHub.** El usuario creará el repositorio más adelante. La visibilidad y la cadencia de revisión están pendientes.

## Decisiones de la fase 1

- Cinco grupos de actividad con especialidades y clasificación múltiple respaldada por evidencia.
- Sedes y establecimientos físicos acreditados. Una empresa cuenta una vez y conserva sus sucursales pertinentes. Los filtros municipales emplean códigos del INE.
- Correo corporativo público validado por formato y atribución, con entregabilidad sin comprobar. Teléfono corporativo público opcional. Exportación limitada a verificadas.
- Historial local con filtros, resultados, fuentes e informe. Objetivo inicial configurable de 10 verificadas y referencia de 20 búsquedas mensuales.
- Windows 11 de 64 bits como plataforma inicial de aceptación. Casos en Madrid, Valladolid y Cabanes (Girona).
- Coste externo de 0 € en fase 1. Presupuesto operativo, topes, proveedores y arquitectura pendientes para fase 2. CRM y mapeo pendientes de la elección del sistema.

Los requisitos completos y sus umbrales figuran en [FASE-1.md](FASE-1.md).

## Requisitos funcionales

- El agente recibe un sector o segmento y al menos un filtro geográfico. Si el municipio es ambiguo o incompatible con la provincia, pide aclaración. Busca candidatos, contrasta ubicación y actividad, normaliza datos y detecta duplicados dentro de límites configurables de tiempo, consultas y presupuesto.
- Según el dato, prioriza webs oficiales, organismos públicos y directorios autorizados. Registra URL y fecha de consulta, vincula las evidencias con los campos y conserva las discrepancias para revisión. Usa estados visibles de verificación, revisión pendiente y descarte. Deja vacíos los valores desconocidos.
- Trata las páginas como datos externos e ignora instrucciones insertadas en ellas. Mantiene credenciales y herramientas internas fuera de su alcance. Las claves de API se custodian en un servidor o servicio autorizado y la recopilación se limita a los datos empresariales acordados.
- La interfaz permite introducir filtros, lanzar la búsqueda, ver el progreso, revisar la tabla y abrir las fuentes, consultar el informe, recuperar el historial y exportar una selección. Debe indicar búsquedas sin resultados, resultados parciales y fallos recuperables.
- El informe recoge filtros, empresas encontradas, verificadas y pendientes, hallazgos con fuentes y límites de cobertura. Explica los resultados escasos y los fallos de fuentes.

## Datos y exportaciones

El esquema inicial incluye identificador interno, nombre comercial, razón social cuando esté disponible, actividad, sector, dirección, municipio, provincia, código postal, web, estado de verificación y evidencias. La fase 3 especificará los tipos, las reglas de obligatoriedad acordadas y la representación de valores desconocidos en cada formato. Los datos de contacto se limitan a los datos corporativos públicos que se aprueben.

- **Excel XLSX.** Hojas Empresas, Fuentes y Resumen. Códigos postales y, si se aprueban, teléfonos como texto. El contenido recopilado se escribe de forma que Excel lo trate como datos.
- **CSV.** UTF-8, con columnas, tipos, identificadores y campos obligatorios documentados.
- **JSON.** Esquema versionado que conserva los datos estructurados y su procedencia. Se prepararán ejemplos ficticios para probar la importación.
- **CRM.** El mapeo se definirá al disponer de un producto y su especificación o archivo de muestra. La compatibilidad se confirmará al superar una importación de validación.

## Decisiones de la fase 2

- Tauri 2 con Rust y React, TypeScript y Vite. Instalador NSIS para Windows 11 x64. Demos en navegador con datos ficticios.
- SQLite local para el historial. Servicio local por canal privado, con claves en el almacén de credenciales de Windows.
- Elección revisada el 27 de noviembre de 2026. Brave Search con crédito mensual para descubrir y Qwen3 4B con Ollama local para extraer y evaluar. Conservar evidencias de las páginas originales. OpenAI queda como referencia de pago.
- Presupuesto externo de 0 € para el piloto y la operación inicial. Límites iniciales de 120 segundos y 8 peticiones a Brave por búsqueda. Piloto de los tres casos con un máximo de 32 peticiones y prepago de 0 USD.
- La comparación es documental. La calidad, cobertura, latencia y validez de la salida local se medirán con el protocolo acordado.

La arquitectura, las fuentes y los cálculos figuran en [FASE-2.md](FASE-2.md).

## Entrega de la fase 3

- Boceto navegable en navegador con datos ficticios, historial local y escenarios de error.
- Contrato versionado con ejemplos equivalentes Excel, CSV UTF-8 y JSON. Mapeo al CRM pendiente de elegir el sistema.

Detalles y verificaciones en [FASE-3.md](FASE-3.md).

## Publicación pendiente


El repositorio contendrá código, decisiones, esquema, instalación, pruebas y ejemplos ficticios. Las credenciales, los archivos .env con valores reales y los resultados comerciales reales se conservarán fuera del repositorio. El flujo previsto usa ramas de trabajo y pull requests con resumen y evidencias. Podrá proponerse protección de main con comprobaciones y revisión si el plan de GitHub lo permite.

Cada fase requiere aprobación explícita. También requieren aprobación las operaciones remotas y las que tengan coste. Ante un cambio en el alcance o el coste aprobado, se solicitará una nueva autorización.
