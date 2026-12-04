# Fase 6 · Revisión en GitHub

La rama `fase-6/publicacion` reúne la revisión de BizRadar 0.4.0 para Windows 11 x64, el esquema de exportación, las pruebas y los resultados del piloto. El pull request está en borrador hacia `main`, con la aceptación del flujo real pendiente.

## Estado de la revisión

- El recorrido instalado se comprobó con datos ficticios en Windows 11 x64. Excel abrió el XLSX guardado desde la aplicación y conservó como texto los códigos postales, los teléfonos y los campos con apariencia de fórmula.
- Qwen3 4B verificó una ficha ficticia en CPU en 71,93 s. En el piloto real, Brave aceptó tres consultas y los tres casos finalizaron por el tiempo de evaluación local. Quedaron cero empresas verificadas y tres pendientes. [Resultados de fase 5](FASE-5.md)
- El piloto inicial y las pruebas posteriores consumieron nueve de los 32 intentos previstos. BizRadar registró 0 € y quedan 23 intentos en el cupo local. [Presupuesto y protocolo](FASE-2.md)

## Latencia de extracción local

BizRadar selecciona hasta cinco fragmentos literales de las páginas públicas de cada candidata. El total de texto enviado a Ollama se limita a 900 caracteres. La selección busca identidad, actividad, dirección física y correo. Rust comprueba los valores y las citas contra las páginas originales antes de verificar una ficha.

La prueba `qwen_muestra_local` ejecuta en serie la extracción y la verificación sobre copias HTML locales con Qwen3 4B en CPU. El límite global es 120 s. La medición comienza después de cargar y analizar las copias, por lo que el piloto integrado también debe contar el tiempo de descubrimiento y descarga.

En la muestra del 30 de noviembre se evaluaron dos aplicadores de impermeabilización de Valladolid. Las dos fichas completaron la evaluación en 101,26 s. Una quedó verificada con cinco evidencias y la otra quedó pendiente porque el nombre devuelto no aparecía literalmente en el texto.

| Candidata | Texto visible | Texto enviado | Tiempo | Estado |
|---|---:|---:|---:|---|
| Valladolid A | 1.740 caracteres | 518 caracteres | 39,90 s | Verificada |
| Valladolid B | 3.975 caracteres | 394 caracteres | 61,30 s | Pendiente |

También pasaron las nueve pruebas automáticas de Rust y el caso ficticio de Ollama, que verificó el correo público frente al distractor y acreditó la ubicación. Se consumieron cero consultas a Brave. La muestra sólo mide extracción y verificación local de dos candidatas de un municipio.

## Búsqueda diagnóstica de Valladolid

El 30 de noviembre se ejecutó desde el binario de producción actualizado la búsqueda de aplicadores de impermeabilización en el municipio de Valladolid (INE 47186), con objetivo de cinco empresas. El usuario confirmó crédito para 30 consultas, prepago de 0 USD y recarga automática desactivada. BizRadar aplicó el cupo restante del piloto.

| Tiempo total | Intentos y respuestas de Brave | Lecturas | Evaluaciones | Verificadas | Pendientes | Coincidencias con la muestra |
|---:|---|---:|---:|---:|---:|---:|
| 103,69 s | 1 intento, 1 respuesta aceptada | 5 | 1 | 0 | 1 | 0 de 4 |

La primera solicitud a Ollama pasó de 3.398 tokens en el piloto anterior a 474 en la repetición. El modelo se cargó en frío en 8,59 s y seguía generando a unos 4 tokens por segundo cuando la llamada alcanzó su límite de 100 s. La ejecución terminó como resultado parcial antes del tope global de 120 s. El historial de SQLite conservó la ficha pendiente y registró 0 €. El contador pasó de 3 a 4 intentos usados.

## Prueba de respuesta compacta de Ollama

Se evaluaron las mismas dos copias HTML con Qwen3 4B en CPU. Las variantes experimentales arrancaron en frío y la medición de referencia se hizo con el modelo cargado. Se midieron los tokens generados y se comprobaron identidad, actividad, establecimiento y correo contra los fragmentos originales.

| Formato | Tokens generados A y B | Tiempo acumulado | Fichas verificadas |
|---|---:|---:|---:|
| Formato de referencia | 241 + 238 | 101,26 s | 1 de 2 |
| Citas compactas en cadenas | 166 + 135 | 93,39 s | 0 de 2 |

La variante de citas en cadenas redujo la respuesta total un 37 %. La primera ficha perdió las citas de identidad y actividad y la segunda perdió la cita de actividad. El caso ficticio sí pasó con esta variante. El ajuste que conservaba los objetos originales y pedía frases más cortas también dejó pendiente la primera ficha y agotó el plazo de la muestra. Se conservó el formato de referencia y se realizaron cero consultas a Brave.

## Selección de citas por índice

BizRadar propone a Ollama citas literales breves de identidad, actividad y correo. El modelo devuelve índices de las opciones que acredita y puede rechazarlas. Rust recupera las citas exactas, las vincula a la página original y aplica las mismas comprobaciones de verificación. Las candidatas sin opciones para los tres campos siguen por la extracción anterior.

| Candidata | Tokens de salida anteriores | Tokens de salida con índices | Evaluación desde frío | Evidencias | Estado |
|---|---:|---:|---:|---:|---|
| Valladolid A | 241 | 160 | 68,69 s | 5 | Verificada |
| Valladolid B | 238 | 153 | 42,18 s | 5 | Verificada |
| **Total** | **479** | **313** | **110,94 s** | **10** | **2 de 2** |

La primera evaluación incluyó la carga del modelo en CPU. La salida bajó un 35 % en total. La medida cubre las dos copias HTML guardadas y excluye descubrimiento y descarga. Se realizaron cero consultas a Brave y el flujo real mantiene pendiente la aceptación.

## Prueba real de Valladolid con el ejecutable candidato

Con autorización del usuario y el crédito diario confirmado en BizRadar, se ejecutó una búsqueda desde el binario de producción con selección de citas por índice. El filtro fue impermeabilización en Valladolid (INE 47186) con objetivo de cinco fichas. El historial conservó el informe parcial al llegar al límite de 120 s.

| Tiempo total | Intentos y respuestas de Brave | Lecturas | Evaluaciones iniciadas | Verificadas | Pendientes | Coincidencias con la muestra |
|---:|---|---:|---:|---:|---:|---:|
| 120,01 s | 1 intento, 1 respuesta aceptada | 9 | 2 | 0 | 2 | 0 de 4 |

Ollama respondió a la primera evaluación en unos 70 s. El verificador dejó la candidata pendiente porque la procedencia corporativa o autorizada quedó sin acreditar. La segunda evaluación seguía en curso al alcanzar el plazo total. SQLite registró cero fichas verificadas, 0 € y 27 intentos en el cupo local.

## Acreditación de fuentes y latencia

Se identificaron ambas fuentes del historial a partir del identificador de su URL. La primera se revisó con la página principal y las páginas de contacto, aviso legal y privacidad disponibles. Los fragmentos no acreditaban correo profesional público. La segunda URL era un listado comercial.

BizRadar conserva como pendientes los listados de Habitissimo bajo la ruta de empresas y las candidatas cuyos fragmentos carecen de correo profesional o dirección física. Estas comprobaciones se hacen antes de la evaluación de la candidata en Ollama. La acreditación de una web propia exige identidad literal y puede corroborarse con un correo público del mismo dominio. Los índices se aplican a los campos con opciones, incluidos los casos con opciones parciales.

La lectura inicial tiene un máximo de 8 s. Las páginas relacionadas comparten otros 8 s. Ollama carga el modelo y las instrucciones comunes en paralelo con el descubrimiento. Se mantienen los 120 s globales y los topes de consultas del piloto.

### Validación del 1 de diciembre

Las dos fuentes problemáticas quedaron pendientes con un motivo explícito y cero evaluaciones en Ollama. Las dos empresas de control se verificaron con seis evidencias cada una. La primera tardó 67,49 s y generó 108 tokens. La segunda tardó 69,64 s y generó 104 tokens en una ejecución separada. Pasaron 13 pruebas de Rust y el caso ficticio de Ollama.

La evaluación conjunta volvió a alcanzar el límite de 120 s. La precarga en frío tardó 26,80 s y se midió por separado. Estas pruebas usaron copias locales, excluyeron las descargas del flujo real y consumieron cero consultas a Brave. Se acotó el catálogo a los segmentos compatibles con las citas de actividad y se redujo la salida de Ollama mediante índices para las direcciones con un único código postal y municipio acreditados.

### Prueba real del 1 de diciembre

Con crédito gratuito de Brave confirmado, prepago de 0 USD y recarga automática desactivada, se ejecutó una búsqueda de Valladolid desde el nuevo binario. BizRadar reservó hasta ocho intentos para esta prueba.

| Tiempo total | Intentos y respuestas de Brave | Lecturas | Evaluaciones iniciadas | Verificadas | Pendientes | Coincidencias con la muestra |
|---:|---|---:|---:|---:|---:|---:|
| 107,12 s | 1 intento, 1 respuesta aceptada | 8 | 1 | 0 | 2 | 0 de 4 |

La primera candidata quedó pendiente por falta de correo profesional publicado y pasó el filtro sin evaluación de Ollama. La segunda quedó pendiente cuando su evaluación alcanzó el límite individual de 100 s. Ollama registró 640 tokens de entrada, con 149 reutilizados de la precarga. El informe quedó en SQLite con 0 € registrados y 26 intentos restantes en el cupo local del piloto.

### Reproducción de la segunda candidata del piloto

Se reprodujo la cancelación en 100,30 s con copias de las tres URLs del diagnóstico. El sitio también enlazaba desde «Empresa» una página corporativa que el selector de enlaces no incluía porque la ruta solo nombraba la actividad. Ahora se sigue ese enlace en el mismo dominio, después de las páginas de contacto y aviso legal que ya se priorizaban.

El filtro exige evidencia de actividad junto al correo profesional y el domicilio. Las palabras de navegación como «Trabajos» dejan de contar por sí solas como prueba de aplicación. Se reúnen fragmentos contiguos del aviso legal y se usan índices para el CIF explícito y el teléfono cuando aparecen en el texto.

La candidata se verificó en **42,07 s** con siete evidencias al usar las copias de las fuentes corporativas, incluida la página de empresa recuperada. La precarga con el modelo residente duró 0,85 s y se midió por separado. Ollama registró 0,04 s de carga, 28,70 s de procesamiento de entrada y 12,84 s de generación. La solicitud tuvo 587 tokens de entrada y 78 de salida. Pasaron 14 pruebas de Rust y la muestra de esta candidata con el control de listado. El diagnóstico consumió cero consultas a Brave y queda pendiente comprobar el resultado desde el flujo real.

### Comprobación local completa del informe parcial

El 2 de diciembre se reprodujo el flujo con ocho páginas guardadas y una fuente lenta simulada. La prueba usó el mismo filtro, evaluador, límite y cierre de informe que la búsqueda real. El listado y la fuente sin correo quedaron pendientes con su motivo y sin evaluación en Ollama. Ollama verificó una empresa de Valladolid con siete evidencias. La fuente lenta quedó pendiente al llegar a los 120 s.

SQLite guardó y recuperó sin cambios un único informe parcial de **120,012 s** con cuatro candidatas, una verificada, tres pendientes, una evaluación y cero consultas a Brave. Se usó un historial temporal. Pasaron también las 14 pruebas automáticas de Rust, las tres de TypeScript y el recorrido de navegador con datos ficticios, incluida la descarga de CSV, XLSX y JSON.

La prueba se repite con `cargo test --locked --manifest-path src-tauri/Cargo.toml replay_informe_parcial -- --ignored --nocapture`. La variable `BIZRADAR_BENCH_HTML` apunta al manifiesto de tres casos de la misma búsqueda de Valladolid: un listado, una fuente insuficiente y una candidata verificable. La reproducción usa copias locales. La comprobación de descubrimiento y descarga en el flujo real sigue aplazada.

### Prueba real del 3 de diciembre

Con crédito gratuito confirmado por el usuario se ejecutó una búsqueda de Valladolid con el binario que incluye el arreglo de descubrimiento y extracción. Se confirmaron ocho intentos para esta prueba.

| Tiempo total | Intentos y respuestas de Brave | Lecturas | Evaluaciones iniciadas | Verificadas | Pendientes | Coincidencias con la muestra |
|---:|---|---:|---:|---:|---:|---:|
| 120,003 s | 3 intentos, 3 respuestas aceptadas | 24 | 2 | 1 | 6 | 0 de 4 |

La candidata que había agotado el tiempo en la prueba anterior se verificó con siete evidencias y un establecimiento en el municipio INE 47186. Es una empresa adicional a las cuatro referencias. Cuatro fuentes quedaron pendientes por falta de correo profesional publicado y el listado comercial también se filtró. Una evaluación quedó en curso al alcanzar el límite global. El historial conserva el informe parcial y registra 0 €, con 23 intentos restantes en el cupo local. La cobertura de Valladolid sigue pendiente de aceptación.

### Ajuste del descubrimiento

En el historial de Valladolid, una referencia de la muestra llegó como séptima candidata y quedó sin completar al vencer el plazo. Dos candidatas correspondían a páginas distintas de un mismo sitio. El orden anterior tomaba las tres primeras URL nuevas de cada respuesta.

El descubrimiento empieza ahora por consultas de contacto y dirección. Ordena los resultados disponibles con señales de correo, domicilio y localidad, da preferencia a dominios distintos y deja al final los listados conocidos. Una URL ya leída como fuente relacionada queda fuera de las siguientes candidaturas. Las señales del buscador sirven para ordenar y la acreditación sigue dependiendo de las páginas originales.

### Prueba del nuevo orden en Valladolid

El 3 de diciembre se compiló el ejecutable de producción sin instalador y se repitió una vez la búsqueda real de impermeabilización en el municipio INE 47186, con el mismo objetivo de cinco fichas.

| Orden de búsqueda | Tiempo total | Consultas aceptadas | Lecturas | Evaluaciones iniciadas | Verificadas | Pendientes | Coincidencias con la muestra |
|---|---:|---:|---:|---:|---:|---:|---:|
| Anterior | 120,003 s | 3 | 24 | 2 | 1 | 6 | 0 de 4 |
| Actual | 120,004 s | 2 | 15 | 3 | 1 | 3 | 0 de 4 |

Las dos ejecuciones verificaron la misma empresa, ajena a la muestra. En la repetición quedó acreditada con diez evidencias. Entre las fichas pendientes hubo una fuente sin correo profesional público, una redirección rechazada y una evaluación sin completar. El historial registró 0 € y quedaron tres consultas del crédito confirmado en BizRadar y 21 intentos del cupo local del piloto. La cobertura de Valladolid sigue por debajo del umbral de aceptación.

### Diagnóstico de aceptación en Valladolid

El ejecutable agrupó tres consultas antes de evaluar las fuentes. El historial local registra los dominios públicos devueltos por Brave y aquellos cuya revisión se inició. Ese rastro permite comprobar la cobertura de descubrimiento sin guardar los fragmentos de Brave.

| Comprobación | Resultado |
|---|---|
| Descubrimiento | Brave devolvió las cuatro referencias entre 19 dominios. |
| Revisión iniciada | Se iniciaron ocho candidatas. Solo una referencia, Cover, llegó a esta etapa y quedó pendiente al vencer el plazo. |
| Precisión | La única ficha marcada como verificada correspondía a un directorio comercial. Es un falso positivo y la cobertura válida fue 0 de 4. |
| Tiempo y consumo | 120,006 s, tres consultas aceptadas, 15 lecturas, una evaluación de Ollama y 0 € registrados. Quedaron 18 intentos locales y cero consultas con crédito confirmado. |

Se amplió el filtro de directorios conocidos y se aplica también tras una redirección. Cada candidatura dispone de una ventana de ocho segundos compartida entre la fuente principal y sus páginas relacionadas. La repetición de aceptación debe acreditar las cuatro referencias y revisar todas las fichas marcadas como verificadas. El ajuste posterior al diagnóstico queda pendiente de medición con crédito habilitado en BizRadar.

### Verificación de las cuatro referencias con fuentes guardadas

El buscador lee hasta tres sitios a la vez con el tope de peticiones compartido. Prioriza enlaces corporativos de la actividad solicitada. Acredita los casos con identidad, actividad, ubicación y correo literales mediante el mismo verificador. Los casos con datos que requieren interpretación pasan a Qwen3 4B. El filtro de directorios también se aplica en la verificación de procedencia.

| Comprobación local | Resultado |
|---|---|
| Tres referencias con coincidencias literales | 0,37 s, 0,24 s y 0,27 s, con seis evidencias por ficha. |
| Referencia que requirió Ollama | 31,22 s y seis evidencias. |
| Directorio de control | Pendiente, sin consulta a Ollama. |
| Resultado acumulado | 4 de 4 referencias acreditadas en 32,25 s de evaluación, sin falsos positivos en el control ni consultas a Brave. |
| Regresiones | 16 pruebas de Rust y tres de TypeScript aprobadas. |

Se usaron copias locales de fuentes públicas. El tiempo acumulado excluye el descubrimiento y la descarga de páginas. El cumplimiento del mismo criterio en una búsqueda real queda pendiente porque BizRadar conserva cero consultas habilitadas. La siguiente ejecución usará el mismo filtro y objetivo que las anteriores.

## Compilación local

Usa la consola x64 de Visual Studio con los prerrequisitos del manual. Los archivos de bloqueo fijan las dependencias de Node.js y Rust. El instalador de referencia ya se instaló y probó en el equipo de desarrollo. [Manual de compilación y uso](README.md)

| Comprobación | Detalle |
|---|---|
| Instalador de referencia | `BizRadar - Business Radar_0.4.0_x64-setup.exe`, NSIS para Windows x64 |
| Ruta generada | `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/` |
| Tamaño y firma | 4.998.271 bytes, sin firma |
| SHA-256 del binario comprobado | `0D4BE0CD1D3D45A0F55D15795C266849AAF9AE8D8C1F95B261579A6565176210` |

El instalador de referencia corresponde al 27 de noviembre. La compilación del 30 de noviembre generó en la misma ruta un instalador NSIS de 5.020.606 bytes, con SHA-256 `F3FFFEFCA9C7B98967F2B19F6F7DF982ADB476B1BA3FA58FEC59126C2B198304`. La búsqueda diagnóstica se ejecutó directamente desde el binario de producción de esa compilación.

La compilación con selección de citas por índice generó el instalador candidato NSIS x64, sin firma, de 5.038.867 bytes. Su SHA-256 es `8CF286FB7B26C89142B9F377EAB4513BC480E7EBF818BACEE6BD0009293679C0`. Se comprobó el arranque del ejecutable de producción en el equipo de desarrollo. Pasaron diez pruebas de Rust, tres de TypeScript, la muestra local de dos candidatas y el caso ficticio de Ollama.

La compilación del 1 de diciembre generó un instalador NSIS x64 sin firma de 5.048.844 bytes. Su SHA-256 es `8D0A0D13982A77AD445D67523E893597D42BF772E54F2647DDEB25F3BAC2B849`. Se comprobó el arranque del nuevo ejecutable y el cupo local de 27 intentos. La confirmación diaria de Brave ya había caducado al comprobarlo.

La compilación posterior con el arreglo de descubrimiento y extracción generó un instalador local de 5.053.047 bytes. Su SHA-256 es `C3356EF7E362C5197D0A2B80F93F032523D006CE48B9A0B21146CB13705CDA03`. Se comprobó el arranque del nuevo ejecutable con 26 intentos en el cupo local.

El candidato posterior al cotejo local generó un instalador NSIS x64 sin firma de 5.091.285 bytes. Su SHA-256 es `17E1D9F6A1152F57ADD057FB4F4A82F13DC284FF25F767FAFEBF7713BFCE192D`.

## Contenido del repositorio

Se comparten el código, el catálogo del INE, los documentos, el esquema y las muestras ficticias. El instalador y las evidencias locales del piloto permanecen en carpetas excluidas de Git. La aplicación conserva la clave en el Administrador de credenciales de Windows y el historial en SQLite. La revisión de Git incluye únicamente recuentos y tiempos agregados del piloto.

## Cierre de la revisión

1. Revisar el diff de la rama `fase-6/publicacion`, el resultado de las pruebas y la huella del instalador de Windows x64. [Pull request en borrador](https://github.com/IsidoroGM/BizRadar_-_Business_Radar/pull/1)
2. La prueba de instalación, historial y exportación en otro equipo Windows x64 queda aplazada por decisión del usuario. La compatibilidad en ese entorno queda por comprobar. [Manual de compilación y uso](README.md)
3. La muestra local de Valladolid acredita las cuatro referencias. Repetir la búsqueda real con crédito habilitado y cotejar cobertura, precisión y latencia antes de ampliar a Madrid y Cabanes. [Casos y umbrales](FASE-5.md)
4. La fusión, la publicación del instalador como versión de GitHub y el despliegue tienen autorizaciones independientes.
