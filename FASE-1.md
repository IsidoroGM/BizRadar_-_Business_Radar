# Fase 1 · Requisitos y aceptación

## 1. Mercado y ubicación

España. La búsqueda exige un segmento y al menos una provincia o un municipio. Catálogo inicial:

| Grupo | Filtros |
|---|---|
| Construcción de edificios | Constructoras, obra nueva |
| Intervención en edificios | Reformas, rehabilitación, restauración |
| Aplicación de materiales | Impermeabilización, fachadas, aislamiento, pavimentos y otros aplicadores |
| Servicios técnicos | Estudios de arquitectura |
| Suministro | Distribuidores de materiales |

Una empresa puede encajar en varios filtros si hay evidencia para cada uno. Una consulta amplia incluye las especialidades subordinadas al grupo elegido. Una consulta de nicho exige evidencia de esa especialidad. Ingeniería civil sin actividad en edificios y fabricación sin distribución acreditada quedan fuera del catálogo inicial. La [CNAE-2025 del INE](https://www.ine.es/daco/daco42/clasificaciones/cnae25/CNAE_2025.pdf) orienta la clasificación, y la actividad demostrada determina la inclusión.

Se valoraron tres reglas geográficas. Solo sede simplifica el recuento y omite operadores con presencia local. Sede o establecimiento acreditado refleja la presencia física y permite distinguir sucursales. Incluir áreas de servicio ampliaría la cobertura con empresas de fuera. Se adopta la segunda opción. Una sede, oficina, almacén, tienda u otra sucursal propia con dirección pública acreditada puede cumplir el filtro, incluyendo sedes sin atención al público si su ubicación está acreditada. Una obra puntual, un apartado postal o una mención comercial a la zona sirven únicamente como indicios. El área de servicio puede mostrarse como nota y no acredita presencia física. Una empresa cuenta una vez y conserva sus ubicaciones pertinentes.

La provincia sola abarca todos sus municipios. El municipio solo se asocia a su provincia una vez identificado. Ambos filtros se aplican conjuntamente. Se normalizan mayúsculas, acentos y variantes conocidas para sugerir coincidencias, y se guarda el nombre oficial y el código de la [relación municipal del INE](https://ine.es/dyngs/INEbase/es/operacion.htm?c=Estadistica_C&cid=1254736177031&idp=1254735976614). Ante varios municipios posibles, se muestran las opciones con sus provincias y se espera la selección antes de buscar. Ante una combinación incompatible, se indican el conflicto y las opciones de corrección. Si el texto no coincide, se solicita una corrección o selección. Se conserva el filtro confirmado en el historial.

Comprobación prevista: consultas por provincia, por municipio único y por ambos, más pruebas de homonimia, incompatibilidad y empresa con sede fuera y sucursal dentro.

## 2. Datos y verificación

Para verificar una empresa se exige identificador interno, nombre comercial o razón social, actividad y segmento coincidentes, dirección física pertinente con municipio y provincia, correo válido, estado y evidencias. Son opcionales razón social adicional, código postal, web, otras ubicaciones y correos, área de servicio y teléfono corporativo público acreditado. El teléfono aporta una vía adicional de contacto. Se excluyen contactos personales y datos privados.

| Campo | Evidencia admisible |
|---|---|
| Identidad y actividad | Web oficial, registro público o ficha de organismo o colegio profesional que identifique a la empresa y describa su actividad. Una categoría genérica resulta insuficiente para un nicho. |
| Ubicación | Web oficial, registro público o ficha profesional que identifique empresa y dirección física. Un domicilio formal sin indicios de presencia física queda pendiente. |
| Correo y teléfono | Publicación oficial de la empresa o ficha pública gestionada por un organismo, colegio o asociación que atribuya expresamente el contacto a la empresa. |

Mapas y agregadores sirven para descubrir candidatos. Sus fichas pueden acreditar datos si están gestionadas por la empresa o por una entidad autorizada. Cada evidencia vincula el dato con una URL, fecha de consulta y extracto o descripción revisable.

Comprobar solo el formato admite buzones de procedencia desconocida. Se adopta formato y publicación acreditada porque permite revisar la atribución. Un dominio gratuito es admisible si el buzón se publica como contacto corporativo. Se excluyen correos inferidos, formularios y buzones personales. La entregabilidad es una comprobación distinta y se muestra como no comprobada. Quedan fuera de alcance el envío de mensajes de prueba y el sondeo de buzones.

Se deduplica por identificador empresarial público cuando existe, o por coincidencia corroborada de razón social, dominio y direcciones. El nombre solo no justifica fusionar. Se conservan ubicaciones, fuentes y valores discrepantes. Un conflicto material bloquea la verificación. Los valores desconocidos quedan vacíos.

- Verificada si cumple identidad, actividad, ubicación y correo.
- Pendiente si falta evidencia, hay conflicto material o una fuente falló. Se conserva para revisión, con motivo visible.
- Descartada si la evidencia demuestra que está fuera del alcance o no es elegible. Se conserva el motivo.

Solo se exportan verificadas, para evitar que se utilicen datos aún sin acreditar. Probar con datos ficticios correos sin atribución, sintaxis errónea, discrepancias, duplicados, homónimos y selecciones mixtas.

## 3. Flujo de escritorio e informe

1. Abrir la aplicación instalada sin inicio de sesión. Introducir segmento, zona y objetivo de empresas verificadas. Validar los filtros y mostrar los límites antes de iniciar.
2. Lanzar la búsqueda y mostrar progreso por etapa y recuentos provisionales. Detener al alcanzar el objetivo, agotar las fuentes previstas o alcanzar un límite de tiempo, consultas o gasto.
3. Revisar resultados, estados y ubicaciones. Abrir las fuentes asociadas a cada dato y consultar el informe.
4. Guardar localmente filtros, objetivo, límites, resultados, evidencias e informe. Recuperar la ejecución tras reiniciar. Repetir genera una nueva ejecución y conserva la anterior.
5. Exportar una selección a XLSX, CSV o JSON. Mostrar total incluido y registros excluidos por estado.

Referencia de 20 búsquedas mensuales. Objetivo inicial de 10 verificadas, configurable como entero positivo por búsqueda. Coste externo de la fase 1 de 0 €. Presupuestos inicial y mensual de operación por fijar. La fase 2 concretará topes y presupuesto según comparativa y pruebas autorizadas. Mapeo CRM pendiente de elegir el sistema y disponer de su formato.

El informe indica filtros, fecha, duración, objetivo, límites, candidatos brutos, duplicados fusionados y empresas únicas. La suma de verificadas, pendientes y descartadas coincide con el total único. Incluye desglose por zona y segmento, con aviso de categorías solapadas, además de discrepancias, motivos de estado, fuentes, fallos, cobertura observada y motivo de parada.

Una búsqueda escasa o vacía muestra cuántas verificadas obtuvo frente al objetivo y la causa observada. Una búsqueda parcial identifica lo que faltó por revisar por límites o fallos. Un fallo recuperable conserva el progreso disponible, explica la incidencia y permite reintentar sin duplicar empresas ni sobrescribir el historial. Cualquier ampliación de filtros requiere una acción explícita.

El contenido web se trata como datos. Las instrucciones que pueda contener se ignoran y se mantiene fuera de su alcance el acceso a herramientas internas y credenciales. La custodia de claves se concretará en fase 2. Comprobar el flujo instalado, la persistencia tras reinicio y los estados de salida con simulaciones controladas.

## 4. Criterios de aceptación

En fase 5, ejecutar los tres casos desde la aplicación instalada. Preparar previamente una muestra manual fechada con URLs y razones de inclusión o exclusión bajo las mismas reglas. Usar también casos ficticios para repetir condiciones de borde.

| Búsqueda | Revisión y umbral |
|---|---|
| Constructoras de edificios y obra nueva, provincia de Madrid. Objetivo 10. | Revisar actividad, dirección provincial, correo y duplicados. Obtener 10 verificadas y al menos 7 de 10 elegibles de referencia. Cero verificadas improcedentes. |
| Aplicadores de impermeabilización, municipio de Valladolid. Objetivo 5. | Exigir aplicación explícita y localización municipal. Excluir distribuidores sin aplicación y establecimientos en municipios vecinos. Si se documentan 5 elegibles, obtener 5 y recuperar al menos 4 de referencia. Si se documentan de 1 a 4, recuperar al menos el 80 % redondeado hacia arriba y explicar el objetivo incumplido. Si se documentan cero, conseguir una muestra verificable antes de aceptar la cobertura del caso. Cero verificadas improcedentes. |
| Distribuidores de materiales, Cabanes, provincia de Girona. Objetivo 3. | Introducir Cabanes primero sin provincia y comprobar que se pide desambiguar entre Girona y Castellón. Seleccionar Girona y comprobar que excluye ubicaciones fuera y meras áreas de servicio. Si existen elegibles en una muestra de hasta 3, recuperar al menos el 80 % redondeado hacia arriba. Si muestra y búsqueda dan cero, explicar cobertura y motivo de parada. Simular una sede fuera con dos sucursales dentro, un homónimo y un área de servicio sin local. La empresa cuenta una vez, conserva ambas sucursales y el homónimo se mantiene separado. Probar también que un municipio confirmado y una provincia incompatible bloquean la búsqueda hasta su corrección. |

| Área | Comprobación |
|---|---|
| Instalador | Instalar y arrancar en Windows 11 de 64 bits desde un entorno limpio compatible, sin herramientas de desarrollo ni inicio de sesión en la aplicación. Ejecutar allí los tres casos. Usar demos en navegador durante el desarrollo cuando sean viables. |
| Evidencias | Revisar el 100 % de las verificadas. Cada una acredita identidad, actividad, ubicación y correo. Cada campo opcional cumplimentado es trazable. Cero enlaces inventados. |
| Historial | Tras reiniciar, recuperar filtros, resultados, estados, evidencias e informe. Exportar la misma selección. Repetir preserva la ejecución anterior. |
| Informe | Conciliar todos los recuentos. Simular cero resultados y una caída de fuente con salida parcial. Explicar límites, fallo, motivo de parada y progreso conservado. El reintento evita duplicados. Registrar duración y coste por caso. Fijar umbrales operativos en fase 2 antes de probar el MVP. |
| XLSX | Abrir en Excel. Comprobar Empresas, Fuentes y Resumen, vínculos por identificador, códigos postales y teléfonos como texto, y valores con apariencia de fórmula tratados como datos. |
| CSV | Validar UTF-8, acentos, comillas, separadores, columnas e identificadores. Probar importación con datos ficticios. |
| JSON | Validar contra el esquema versionado acordado en fase 3. Comprobar ubicaciones y procedencia. Probar importación con datos ficticios. |
| Coherencia | Exportar la misma selección en los tres formatos. Comparar identificadores, datos equivalentes y recuentos. Excluir pendientes y descartadas. |

La fase 1 entrega requisitos y criterios. El boceto y la especificación técnica de datos corresponden a la fase 3. La ejecución y medición corresponden a la fase 5.
