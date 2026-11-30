# Fase 6 · Revisión en GitHub

La rama `fase-6/publicacion` reúne la revisión de BizRadar 0.4.0 para Windows 11 x64, el esquema de exportación, las pruebas y los resultados del piloto. El pull request se plantea en borrador hacia `main`, con la aceptación del flujo real pendiente.

## Estado de la revisión

- El recorrido instalado se comprobó con datos ficticios en Windows 11 x64. Excel abrió el XLSX guardado desde la aplicación y conservó como texto los códigos postales, los teléfonos y los campos con apariencia de fórmula.
- Qwen3 4B verificó una ficha ficticia en CPU en 71,93 s. En el piloto real, Brave aceptó tres consultas y los tres casos finalizaron por el tiempo de evaluación local. Quedaron cero empresas verificadas y tres pendientes. [Resultados de fase 5](FASE-5.md)
- El piloto consumió tres de los 32 intentos previstos. BizRadar registró 0 € y quedan 29 intentos en el cupo local. Para repetir el ensayo hace falta comprobar primero la latencia con extractos representativos y reconfirmar el crédito del día. [Presupuesto y protocolo](FASE-2.md)

## Compilación local

Usa la consola x64 de Visual Studio con los prerrequisitos del manual. Los archivos de bloqueo fijan las dependencias de Node.js y Rust. El instalador de referencia ya se instaló y probó en el equipo de desarrollo. [Manual de compilación y uso](README.md)

| Comprobación | Detalle |
|---|---|
| Instalador de referencia | `BizRadar - Business Radar_0.4.0_x64-setup.exe`, NSIS para Windows x64 |
| Ruta generada | `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/` |
| Tamaño y firma | 4.998.271 bytes, sin firma |
| SHA-256 del binario comprobado | `0D4BE0CD1D3D45A0F55D15795C266849AAF9AE8D8C1F95B261579A6565176210` |

La huella identifica el archivo comprobado. Una nueva compilación genera su propia huella.

## Contenido del repositorio

Se comparten el código, el catálogo del INE, los documentos, el esquema y las muestras ficticias. El instalador y las evidencias locales del piloto permanecen en carpetas excluidas de Git. La aplicación conserva la clave en el Administrador de credenciales de Windows y el historial en SQLite. La revisión de Git incluye únicamente recuentos y tiempos agregados del piloto.

La aceptación del flujo real exige demostrar que Ollama completa la evaluación de extractos representativos dentro del plazo y contrastar la cobertura de los tres casos. La fusión, la publicación del instalador como versión de GitHub y el despliegue tienen autorizaciones independientes.
