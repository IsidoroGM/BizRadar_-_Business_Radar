# BizRadar - Business Radar

Aplicación personal para Windows 11 x64. Busca empresas españolas de construcción por actividad y zona, contrasta evidencias y permite exportar las empresas verificadas. Usa el [contrato de la fase 3](FASE-3.md) y conserva el historial en SQLite, en `%LOCALAPPDATA%\es.buscadorempresas.desktop\historial.sqlite3`. La aplicación abre directamente, sin cuenta de usuario.

> **Estado del MVP.** El flujo ficticio y la exportación se verificaron en Windows 11 x64. La selección de citas por índice verificó dos fichas de Valladolid a partir de copias HTML locales en 110,94 s. Las búsquedas reales ejecutadas quedaron parciales por el tiempo de evaluación de Ollama. La aceptación del flujo real sigue pendiente. [Resultados de fase 5](FASE-5.md) · [Revisión de fase 6](FASE-6.md)

## Compilar y ejecutar

Instala Node.js LTS con npm, Rust estable para `x86_64-pc-windows-msvc`, Microsoft C++ Build Tools con **Desarrollo para el escritorio con C++** y un SDK de Windows. Windows 11 normalmente incluye WebView2. Abre una consola **x64 Native Tools Command Prompt** o una consola donde Visual Studio esté disponible para Rust. [Prerrequisitos oficiales de Tauri](https://v2.tauri.app/start/prerequisites/)

Ejecuta estos comandos desde la raíz del repositorio.

```powershell
rustup target add x86_64-pc-windows-msvc
npm ci
npm run tauri dev
```

Genera el instalador con los siguientes comandos.

```powershell
npm run tauri build -- --bundles nsis --target x86_64-pc-windows-msvc
Get-ChildItem src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis
```

Ejecuta el archivo `*-setup.exe` generado y abre **BizRadar - Business Radar** desde Inicio. La configuración NSIS instala para el usuario actual. El instalador se genera sin firma y Windows puede mostrar un aviso de editor desconocido o SmartScreen según la política del equipo. Comprueba la procedencia y el hash local antes de ejecutar. [Instalador NSIS en Tauri](https://v2.tauri.app/distribute/windows-installer/)

La demo se inicia con `npm run dev` en [127.0.0.1:1420](http://127.0.0.1:1420/). Para ver la versión compilada, ejecuta `npm run build` y `npm run preview`, y abre [127.0.0.1:4173](http://127.0.0.1:4173/). La demo contiene datos ficticios y usa el almacenamiento del navegador para el historial. El [boceto aprobado](boceto/index.html) sigue disponible como referencia.

## Usar y revisar

1. Elige segmento, provincia, municipio y objetivo. Puedes buscar por provincia, por municipio o por ambos. Si escribes Cabanes con la provincia vacía, elige entre Girona y Castellón/Castelló. La búsqueda se bloquea ante una combinación incompatible.
2. Usa **Datos ficticios** para probar Normal, Escaso, Vacío, Parcial o Fallo recuperable. En una ejecución terminada, **Repetir** o **Reintentar** crea una entrada independiente en el historial.
3. Consulta **Ver fuentes** para revisar los valores, extractos, ubicaciones y discrepancias de cada empresa. El correo se verifica por formato y publicación atribuida. La entregabilidad queda sin comprobar.
4. Marca las empresas verificadas y abre **Revisar exportación**. Los tres botones usan la misma selección, identificador de búsqueda y fecha de exportación mientras se mantenga abierta la revisión. XLSX contiene Empresas, Fuentes y Resumen. CSV usa UTF-8 sin BOM, comillas y finales CRLF. JSON usa el [esquema de exportación v1](exportacion.schema.json). El CSV protege los textos según las reglas de transporte de la fase 3. Para volver a importar, lee los teléfonos, identificadores y códigos como texto.

## Brave y Ollama

Instala Ollama para Windows. Si ya está abierto, sal del icono de la bandeja antes de iniciar otra instancia. Los siguientes comandos arrancan el servicio en la dirección de bucle local.

```powershell
$env:OLLAMA_HOST = '127.0.0.1:11434'
ollama serve
```

Usa otra consola para descargar el modelo y comprobar que el servicio escucha solo en la dirección local.

```powershell
$env:OLLAMA_HOST = '127.0.0.1:11434'
ollama pull qwen3:4b
ollama list
Get-NetTCPConnection -LocalPort 11434 -State Listen | Select-Object LocalAddress,LocalPort
```

El servicio debe escuchar en `127.0.0.1` o `::1`. La aplicación usa la dirección IPv4 local fija y comprueba Qwen3 4B antes de consumir crédito de Brave. Las páginas web solo se envían al modelo local y se tratan como datos externos. [Ollama para Windows](https://docs.ollama.com/windows) · [Qwen3 4B](https://ollama.com/library/qwen3:4b)

Durante la verificación se preparó una copia portátil de Ollama con el modelo en este equipo. Desde la raíz del repositorio puedes reiniciarla con los siguientes comandos si conservas la carpeta local de herramientas.

```powershell
$env:OLLAMA_HOST = '127.0.0.1:11434'
$env:OLLAMA_MODELS = Join-Path $PWD '.mvp-tools/ollama-models'
$env:OLLAMA_NO_CLOUD = 'true'
$env:OLLAMA_VULKAN = '0'
& .\.mvp-tools\ollama\ollama.exe serve
```

En la cuenta de Brave Search, comprueba el crédito disponible, prepago **0 USD** y recarga automática desactivada. En **Configurar Brave y Ollama**, guarda la clave y confirma cuántas consultas cubre el crédito restante de tu cuenta. La clave se guarda en el Administrador de credenciales de Windows. Puedes dejar vacía la clave al volver a confirmar el saldo. La confirmación manual caduca a medianoche UTC. Usa el modo **Brave y Ollama** solo con esas condiciones comprobadas. [Panel y condiciones de Brave](https://api-dashboard.search.brave.com/documentation/resources/help-feedback)

La aplicación reserva localmente cada intento antes de enviarlo. Permite hasta 8 intentos por búsqueda, hasta 120 segundos de ejecución y hasta 32 intentos acumulados para el piloto. Dentro de esos topes, toma hasta tres URL nuevas por consulta y realiza hasta 28 peticiones a páginas originales y 10 evaluaciones de Ollama. Un fallo transitorio de Brave puede producir un reintento dentro de los topes y del tiempo disponible. El informe distingue los intentos de las respuestas satisfactorias y el panel de Brave refleja el consumo efectivo. Al agotar la cuota o perder la confirmación se detienen las consultas. El presupuesto externo aprobado es de 0 €.

Para el piloto técnico se prevén Madrid (constructoras, 10), Valladolid (impermeabilización en el municipio, 5) y Cabanes de Girona (distribuidores, 3), con una única repetición diagnóstica total. Los intentos, fuentes, resultados, incidencias y duración quedan en el informe. La aceptación formal y el mapeo al CRM corresponden a trabajos posteriores.

## Comprobaciones reproducibles

```powershell
npm run build
npm test
cargo test --locked --manifest-path src-tauri/Cargo.toml
```

Con Qwen3 4B descargado y Ollama local en marcha, este comando prueba la extracción con un texto ficticio y un correo distractor.

```powershell
cargo test --locked --manifest-path src-tauri/Cargo.toml qwen_local -- --ignored --nocapture
```

Para repetir la medida sobre páginas guardadas, asigna a `BIZRADAR_BENCH_HTML` la ruta de un manifiesto JSON local. Contiene al menos dos casos con `label`, `query`, `pages` como pares de URL original y ruta HTML relativa, y `eligible` con el estado verificado esperado. Ejecuta `cargo test --locked --manifest-path src-tauri/Cargo.toml qwen_muestra_local -- --ignored --nocapture`. La prueba usa Ollama en bucle local y un plazo común de 120 s.

Con `npm run dev` en otra consola y Edge instalado, `node tests/recorrido.mjs` comprueba el recorrido en el navegador. Con la aplicación de prueba cerrada, pasa al script la ruta del ejecutable Tauri para probar el recorrido nativo con datos ficticios y la reapertura del historial. En una cuenta de Windows de prueba sin clave de Brave puedes activar esa comprobación adicional con `$env:MVP_TEST_MISSING_BRAVE = '1'`. El script habilita temporalmente la depuración local de WebView2 para su propio proceso.

El catálogo incluye la relación oficial del 1 de enero de 2026 y los cambios de denominación publicados y aplicables hasta el 27 de noviembre de 2026. Se regenera con PowerShell 7 desde la raíz mediante `./scripts/update-ine.ps1`. [Relación municipal del INE](https://www.ine.es/daco/daco42/codmun/diccionario26.xlsx) · [Provincias](https://www.ine.es/daco/daco42/codmun/cod_provincia.htm) · [Modificaciones](https://www.ine.es/daco/daco42/codmun/codmun_anual.htm)
