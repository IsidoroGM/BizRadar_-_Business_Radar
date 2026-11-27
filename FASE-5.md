# Fase 5 · Pruebas de aceptación de BizRadar

La fase se aprobó el 27 de noviembre de 2026. Se verificaron el flujo ficticio de escritorio, la escritura nativa de XLSX, la apertura en Excel y la extracción completa de un caso ficticio con Qwen3 4B. La aceptación de búsquedas reales queda pendiente del piloto con Brave. Coste externo observado de **0 €**.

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

La última comprobación local mostró el crédito sin confirmar y el contador del piloto en cero. Para habilitarlo, la cuenta debe mostrar crédito suficiente, prepago de **0 USD** y recarga automática desactivada. La clave se guarda desde la aplicación en el Administrador de credenciales de Windows. [Documentación de facturación de Brave](https://api-dashboard.search.brave.com/documentation/resources/help-feedback)

El límite global sigue siendo **32 peticiones**. Los tres casos tienen un máximo de 8 peticiones por búsqueda y 120 s por ejecución, incluidos los reintentos. Se reserva el resto del cupo para una repetición diagnóstica. La aceptación requiere revisar toda la salida verificada, conciliar el informe con el historial y cotejar la cobertura con la muestra. La medición de 71,93 s corresponde a una sola ficha ficticia y deja abierta la capacidad de obtener los volúmenes previstos en el equipo.

Se registraron **0 peticiones a Brave** durante esta fase. Quedan pendientes la medición real de cobertura, precisión, duplicados y tiempos en los tres casos, así como una prueba del instalador en una máquina Windows separada. La publicación de la fase 6 continúa sujeta a autorización.
