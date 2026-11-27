# Fase 4 · Implementación y verificación del MVP

La implementación local se realizó en `fase-4/mvp` a partir del boceto aprobado. El recorrido usa React y TypeScript en el navegador y en Tauri 2 para Windows. En escritorio, Rust ejecuta el trabajo de proveedores y SQLite guarda cada ejecución como una instantánea. Las instrucciones de uso, compilación y configuración figuran en el [manual](README.md).

## Comprobaciones con datos ficticios

| Comprobación | Resultado |
|---|---|
| Catálogo del INE | 8.132 códigos municipales únicos y 52 provincias y ciudades autónomas. Se comprobó Cabanes en Girona y Castellón/Castelló, la selección por código y el bloqueo de una provincia incompatible. |
| Recorrido en Edge | Búsqueda, evidencia, informe, escenarios normal, escaso, vacío, parcial y de fallo, reintento, historial tras recargar y descarga de XLSX, CSV y JSON. |
| Escritorio de desarrollo | Recorrido repetido en Windows 11 Pro de 64 bits, compilación 26200. Reapertura de SQLite tras cerrar y lanzar otro proceso. La prueba sin credencial terminó con cero consultas y conservó su informe. |
| Instalación NSIS | Primera instalación por usuario con un historial vacío. Tras instalar el paquete final, se repitió el recorrido con historial previo. Se verificaron el ejecutable x64, el arranque y la reapertura del historial en la misma máquina Windows de desarrollo. |
| Contrato de exportación | Validación JSON Schema 2020-12. El lector comparó identificadores, metadatos, datos, ubicaciones, evidencias y recuentos con CSV y las tres hojas XLSX. El código postal `01005`, el teléfono con prefijo más y el texto con apariencia de fórmula se recuperaron como texto. |
| Motor Rust | Pruebas de presupuesto acumulado tras reiniciar, clasificación de fallos de proveedor y espera de reintento, lectura de HTML, evidencias literales, correos sin atribución y malformados, sucursales, homónimos y discrepancias materiales. |

Pasaron las tres pruebas de TypeScript y las siete pruebas automáticas de Rust que no requieren el modelo. Las descargas se comprobaron en Edge y el contenido se reabrió con lectores de archivos. La confirmación manual del diálogo Guardar de Windows queda pendiente.

## Instalador generado

- Archivo `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/Buscador de empresas_0.4.0_x64-setup.exe`.
- Tamaño de 4.999.093 bytes y SHA-256 `77E0294C225CB9B6E3F205EE645D35EE103B03C5572E21FBF99597292FBA4B1F`.
- La instalación silenciosa por usuario retornó el código 0. El ejecutable instalado es x64 y difiere del compilado en los tres bytes de la marca NSIS de Tauri. El instalador quedó sin firma. SmartScreen en una instalación interactiva y el arranque en una máquina separada quedan por comprobar.

## Proveedores y coste

La integración de Brave se verificó con entradas de prueba, clasificación de respuestas y reservas locales. Las pruebas también cubrieron la falta de clave en el Administrador de credenciales de Windows. El saldo y el prepago de Brave siguen sin poder confirmarse en esta cuenta de pruebas. Se enviaron **0 peticiones a Brave** y se incurrió en **0 € de coste externo**. Queda pendiente el piloto técnico con resultados reales de Madrid, Valladolid y Cabanes y su medición de cobertura, consumo y tiempos por caso.

Se descargó `qwen3:4b` en Ollama 0.40.18 y se comprobó la escucha en `127.0.0.1:11434`. Una consulta reducida extrajo correctamente un correo corporativo ficticio en JSON en 5,57 s.

El esquema completo sigue pendiente de una verificación satisfactoria. La primera prueba en CPU agotó 40,05 s. Una segunda devolvió JSON en 76,80 s y dejó el registro pendiente por falta de acreditación de la procedencia. Vulkan agotó el tiempo de detección de GPU. De vuelta en CPU, la prueba del esquema completo agotó 100,15 s. Se acotaron el contexto a 6.144 tokens y los extractos a 3.000 caracteres por página. El tope de la búsqueda completa sigue siendo de 120 s.

La aceptación formal de la fase 5 requiere autorización expresa. El mapeo e importación al CRM siguen pendientes de que se elija el sistema.
