# Roadmap de BizRadar

Estado al 3 de diciembre de 2026. Las fases 1 y 2 están cerradas. El boceto de fase 3 está aprobado. La fase 4 está entregada con las limitaciones de validación registradas. La fase 5 está aprobada y las pruebas locales están completadas. La reproducción local de Valladolid acredita las cuatro referencias. La aceptación en búsqueda real sigue pendiente y la revisión de fase 6 continúa en borrador.

## Fase 1. Alcance y criterios de aceptación

Entregada en [FASE-1.md](FASE-1.md). Los acuerdos consolidados figuran en [DECISIONES.md](DECISIONES.md).

- **Trabajo.** Cerrar segmentos, significado de ubicación, fuentes, campos, criterio de correo válido, nivel de detalle del informe y alcance del historial. Usar 20 búsquedas mensuales como referencia y acordar cómo fijar el objetivo de empresas por búsqueda.
- **Entrega y comprobación.** Requisitos y criterios de aceptación revisados por el usuario. Acordar un caso amplio en una provincia, un nicho en un municipio y un caso con sucursales, homónimos o pocos resultados. Definir qué acredita cada estado del registro.
- **Coste previsto.** 0 € de coste externo.

## Fase 2. Arquitectura, proveedores y presupuesto

Entregada en [FASE-2.md](FASE-2.md). Incluye la arquitectura elegida, comparativa, presupuesto y protocolo de prueba. Elección revisada el 27 de noviembre. Brave Search con créditos y Qwen3 4B local, con presupuesto externo de 0 €. Las mediciones quedan pendientes del piloto.

- **Trabajo.** Elegir tecnología de escritorio, vía para las demos, persistencia y custodia de claves. Consultar documentación oficial actualizada y comparar modelos gratuitos adecuados, OpenAI Responses API con búsqueda web, Gemini con Google Search, Claude con búsqueda web y búsqueda independiente con un modelo de extracción, validación e informe.
- **Entrega y comprobación.** Comparativa para descubrimiento y para evaluación de evidencias e informe. Registrar fecha de consulta, identificadores exactos, disponibilidad, calidad esperada en español, citas, procedencia, formato estructurado, límites, latencia y tarifas. Comprobar si búsqueda y esquema se pueden combinar en una llamada y el impacto de usar dos. Revisar condiciones de almacenamiento y exportación. Recomendar una opción para el MVP y una alternativa con la evidencia disponible.
- **Coste previsto.** Estimar coste por 100 búsquedas, por empresa válida y para unas 20 búsquedas mensuales, indicando consultas, tokens y reintentos. Proponer una prueba pequeña con los tres casos acordados. Cualquier ejecución con coste requiere autorización previa y un límite aprobado.

## Fase 3. Boceto, datos y exportaciones

Entregada en [FASE-3.md](FASE-3.md), con boceto navegable, contrato de datos y ejemplos revisados. Coste externo incurrido de 0 €.

- **Trabajo.** Diseñar filtros, progreso, tabla, fuentes, informe, historial y exportación, incluidos los estados vacío, parcial y de error recuperable. Definir campos, evidencias, discrepancias, identificadores, tipos, obligatoriedad y valores desconocidos.
- **Entrega y comprobación.** Boceto aprobado antes de implementar la interfaz y especificaciones revisables de Excel, CSV UTF-8 y JSON versionado, con ejemplos ficticios. Si se ha elegido CRM, definir el mapeo a partir de su especificación o plantilla.
- **Coste previsto.** 0 € de coste externo.

## Fase 4. Implementación del MVP

1. Construir filtros, progreso, revisión e historial con datos ficticios y mostrar una primera demo.
2. Integrar búsqueda, verificación, normalización y deduplicación. Incorporar límites de tiempo, consultas y gasto, trazabilidad por campo y controles para tratar contenido web como datos externos.
3. Completar informe, exportaciones e instalador. Preparar instrucciones reproducibles y ejemplos ficticios.

- **Entrega y comprobación.** Incrementos revisables mediante demos y una versión instalable para recorrer el flujo completo. Cada incremento incluye comprobaciones y limitaciones observadas.
- **Coste y operaciones.** Presupuesto externo de 0 €. Implementación local en `fase-4/mvp`, sin publicación. La prueba real se condiciona a clave de Brave configurada y a confirmar saldo, prepago de 0 USD y recarga automática desactivada.

Se verificaron la demo en Edge, el escritorio instalado, la recuperación del historial y la equivalencia de los tres formatos con datos ficticios. La prueba reducida de Ollama extrajo un correo. Siguen pendientes una verificación satisfactoria del esquema completo y el piloto real de Brave. Los resultados están en [FASE-4.md](FASE-4.md). El [manual](README.md) documenta la compilación, el recorrido y la configuración.

## Fase 5. Pruebas y aceptación del MVP

- **Trabajo.** Ejecutar los tres casos acordados desde la aplicación instalada. Medir pertinencia del sector y la zona, exactitud de campos, cobertura frente a una muestra de referencia, duplicados, citas verificables, tiempo y coste. Probar además la persistencia del historial y los estados sin resultados, parciales y de error.
- **Entrega y comprobación.** Mostrar evidencias de actividad, ubicación y correo según el criterio aprobado. Conciliar los recuentos del informe con los resultados y comprobar que el historial recupera filtros, registros, fuentes e informe. Abrir el Excel y comprobar sus hojas, códigos postales y teléfonos aprobados como texto, así como el tratamiento de valores que puedan parecer fórmulas. Validar CSV y JSON y probar la importación con datos ficticios. Si se ha definido un CRM, validar el mapeo con una importación de muestra.
- **Coste previsto.** 0 €. Se mantienen el máximo de 32 peticiones a Brave durante el piloto y los límites de 8 peticiones y 120 segundos por búsqueda.

La aplicación instalada y el guardado en Excel se comprobaron con datos ficticios. Qwen3 4B verificó un caso ficticio completo. Se contrastó el piloto con la muestra manual. Brave aceptó las tres consultas, pero la evaluación en CPU agotó su plazo en los tres casos. Quedaron cero verificadas y tres pendientes. Los resultados constan en [FASE-5.md](FASE-5.md).

## Fase 6. Publicación en GitHub y despliegue opcional

- **Trabajo.** Publicar en el repositorio que cree el usuario mediante ramas y pull requests revisables. Incluir código, decisiones, esquema, instrucciones, pruebas, ejemplos ficticios y evidencias de aceptación. Proponer protección de main si el plan lo permite. Incluir despliegue si el usuario lo solicita.
- **Entrega y comprobación.** Versión reproducible en GitHub con instalador e instrucciones. Comprobar que credenciales, archivos .env con valores reales y resultados comerciales reales quedan fuera del repositorio.
- **Coste y operaciones.** Se autorizó subir la rama de fase 6 y abrir un pull request en borrador hacia `main`. La revisión conserva el estado de aceptación pendiente. La fusión, la publicación de una versión y el despliegue requieren autorización propia. [Revisión de fase 6](FASE-6.md).

## Aprobación y cierre

Antes de cada fase se presentan la propuesta, las decisiones pendientes, las operaciones que se quieren realizar, el coste y las comprobaciones previstas. El trabajo empieza tras una instrucción inequívoca, por ejemplo «Apruebo la fase 1». Una aprobación cubre las operaciones y el coste que se indiquen. Los cambios requieren nueva autorización.

Al cierre de cada fase se entregan los cambios, las pruebas y las limitaciones. El MVP se acepta cuando el usuario puede ejecutar la búsqueda de prueba acordada desde la interfaz instalada, comprobar ubicaciones y fuentes, revisar el informe, abrir el Excel y validar el CSV y el JSON. La publicación de la versión reproducible y documentada en GitHub queda sujeta a aprobación final.
