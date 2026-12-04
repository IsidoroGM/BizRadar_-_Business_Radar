# Fase 5 · Pruebas de aceptación de BizRadar

La fase se aprobó el 27 de noviembre de 2026. Se verificaron el flujo ficticio de escritorio, la escritura nativa de XLSX, la apertura en Excel y la extracción completa de un caso ficticio con Qwen3 4B. El piloto real se ejecutó el 27 de noviembre. Brave respondió en los tres casos y la evaluación local dejó cada búsqueda parcial. La aceptación sigue pendiente.

## Escenarios de referencia

La muestra manual fechada se conserva en `.mvp-tools/fase5-muestra-manual.md`, fuera del control de versiones. Se comprobó cada referencia contra páginas públicas con identidad, actividad, presencia física dentro del filtro y correo empresarial publicado. La entregabilidad queda sin comprobar.

| Caso | Filtro y objetivo | Referencia manual | Criterio del piloto |
|---|---|---|---|
| Madrid | Constructoras de edificios y obra nueva en la provincia. Objetivo 10. | 10 elegibles con evidencia. | Obtener 10 verificadas, recuperar al menos 7 de la muestra y lograr cero verificadas improcedentes. |
| Valladolid | Aplicadores de impermeabilización en el municipio INE 47186. Objetivo 5. | 4 elegibles. Hay además controles por domicilio, correo o actividad insuficiente. | Recuperar las 4 referencias de acuerdo con el umbral del 80 % redondeado hacia arriba. Explicar la diferencia frente al objetivo y revisar que ninguna verificada sea improcedente. |
| Cabanes | Distribuidores en Cabanes, Girona, INE 17030. Objetivo 3. | Cero elegibles acreditados en la revisión exploratoria. Hay controles de homónimos, municipios cercanos y actividad distinta. | Rechazar los casos fuera de alcance. Si el piloto también devuelve cero, documentar su cobertura y causa de parada. |

La muestra es un conjunto de referencia y sus recuentos describen la revisión manual. La cobertura real requiere cotejar la salida de la aplicación instalada.

## Comprobaciones locales

| Comprobación | Resultado |
|---|---|
| Catálogo, recorrido de escritorio e historial | Pasó la prueba instalada con Cabanes ambiguo, provincia incompatible, búsqueda normal, casos escasos, vacíos y parciales, fallo recuperable, reintento y recuperación del historial tras cerrar y volver a abrir. La prueba sin clave conservó su informe y registró 0 consultas y 0 lecturas. |
| Escritura nativa y Excel | Se pulsó Guardar en el selector nativo de Windows y se abrió el archivo resultante en Microsoft Excel 16.0 en modo de solo lectura. Coincidieron las hojas Empresas, Fuentes y Resumen, una empresa y siete evidencias enlazadas. Excel leyó el código postal 17761 y el teléfono con prefijo +34 como cadenas. El detalle que empieza por igual permaneció como texto. |
| CSV, JSON y XLSX | Pasaron las tres pruebas TypeScript. Incluyen relectura de CSV y XLSX, cotejo con JSON Schema 2020-12, selección elegible, datos y metadatos, evidencias, ubicaciones, código con cero inicial y protección de textos con apariencia de fórmula. |
| Qwen3 4B local | La compilación anterior respondió en 68,77 s y dejó el caso pendiente al omitir identidad, actividad y correo. La variante que recupera las citas de la fuente respondió en 54,38 s, con las mismas omisiones. Con los tres campos obligatorios en el esquema, el caso ficticio completo se verificó en 71,93 s en CPU. Seleccionó el correo corporativo acreditado frente al distractor y vinculó la dirección con INE 47186. |
| Procedencia de las citas | El modelo devuelve valores literales y números de página. Rust recupera la cita de la página indicada, rechaza valores ausentes y aplica las reglas de verificación a la evidencia. Se comprobó también la integridad de una cita al recortar texto con caracteres Unicode. |

Pasaron las ocho pruebas automáticas de Rust que no requieren el modelo y la prueba adicional del esquema completo con Ollama.

El archivo ficticio guardado durante la prueba está en `.mvp-tools/fase5-exportacion-nativa.xlsx`. Las pruebas del esquema y del recorrido se pueden repetir con los comandos descritos en el [manual](README.md).

## Instalador de la revisión

El instalador sin firma `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/BizRadar - Business Radar_0.4.0_x64-setup.exe` se instaló localmente y el recorrido ficticio pasó en el ejecutable x64 tras reabrir el historial existente. Tamaño de 4.998.271 bytes y SHA-256 `0D4BE0CD1D3D45A0F55D15795C266849AAF9AE8D8C1F95B261579A6565176210`.

## Piloto y criterio de cierre

El 27 de noviembre BizRadar confirmó el cupo local de 32 peticiones y la clave configurada. Se ejecutó una búsqueda por caso desde el instalador de esta fase. El 30 de noviembre se recuperaron las tres ejecuciones guardadas en SQLite y se cotejaron sus recuentos con el contador del piloto. La confirmación de crédito del día 27 ha caducado. Los 29 intentos restantes corresponden al cupo local del piloto.

El límite global sigue siendo **32 peticiones**. Los tres casos tienen un máximo de 8 peticiones por búsqueda y 120 s por ejecución, incluidos los reintentos. Se reserva el resto del cupo para una repetición diagnóstica. La aceptación requiere revisar toda la salida verificada, conciliar el informe con el historial y cotejar la cobertura con la muestra. La medición de 71,93 s corresponde a una sola ficha ficticia y deja abierta la capacidad de obtener los volúmenes previstos en el equipo.

### Resultado del piloto real del 27 de noviembre

| Caso | Peticiones aceptadas por Brave | Lecturas | Evaluaciones iniciadas | Duración | Verificadas | Pendientes |
|---|---:|---:|---:|---:|---:|---:|
| Madrid | 1 | 4 | 1 | 106,94 s | 0 de 10 | 1 |
| Valladolid | 1 | 5 | 1 | 102,97 s | 0 de 5 | 1 |
| Cabanes, Girona | 1 | 3 | 1 | 102,70 s | 0 de 3 | 1 |
| **Total** | **3** | **12** | **3** | **312,61 s** | **0** | **3** |

Las tres ejecuciones quedaron parciales por tiempo de evaluación de Ollama. Cada informe conserva un candidato pendiente sin evidencias acreditadas. Los registros del modelo muestran entradas de 3.602, 3.398 y 3.182 tokens y cancelación durante la evaluación en CPU. BizRadar limita cada llamada al modelo a 100 s y cada búsqueda a 120 s. El resultado del ensayo ficticio de 71,93 s no representa ese volumen de entrada.

Madrid y Valladolid quedaron en 0 coincidencias verificadas frente a 10 y 4 referencias, respectivamente. En Cabanes, la detención en el primer candidato deja sin medir la escasez del mercado. La precisión de los registros verificados y la deduplicación con fuentes reales quedan sin evaluar.

BizRadar registró **0 €** y 3 intentos aceptados dentro del crédito confirmado. El saldo efectivo se consulta en el panel de Brave. La repetición diagnóstica quedó disponible. Para que esa repetición aporte evidencia, primero hay que demostrar localmente que el procesamiento de páginas reales cabe en el plazo y después reconfirmar el crédito del día en BizRadar. También queda pendiente una prueba del instalador en una máquina Windows separada. La publicación de la fase 6 continúa sujeta a autorización.
