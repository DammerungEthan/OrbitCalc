# OrbitCalc: guía para agentes

Calculadora y visualizador de órbitas keplerianas en Rust (`eframe`/`egui`).
Versión 0.5. Estado detallado en `PROJECT_STATUS.md`.

## Comandos

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run --release
```

La CI ejecuta lo mismo en Linux y Windows. Ojo: `cargo test | grep ...` oculta el
código de salida; usa `set -o pipefail` antes de encadenar un commit.

## Reglas del código

- `physics/` y `models/` no dependen de la interfaz. Todo cálculo nuevo va ahí y
  lleva un test con valores obtenidos **fuera** de la biblioteca.
- SI y radianes dentro; km, grados y kg solo en `models/` y la interfaz.
- Las órbitas se guardan como `(p, e)`; `a < 0` en hipérbolas.
- Todo texto visible va en inglés y español (`Lang::pick`, o `Lang::term` para
  nombres de `models/`; un test exige la traducción).
- Las lecciones van en `content/<es|en>/`, no en el catálogo: español e inglés con
  la misma forma (lo exige un test); en portugués se muestran en inglés. Sus
  cifras son huecos `@{nombre}` calculados en `models/lesson.rs`.
- Los errores llegan a la interfaz como `ErrorKind`, nunca como frases fijas.
- La geometría se dibuja desde las ecuaciones exactas, sin perspectiva.
- En reposo la aplicación no redibuja. Solo la animación pide más fotogramas.
- No debilitar un test para que pase.
- La fuente de `egui` no tiene todos los símbolos (`⚙`, `⁻` salen como cuadros).

## Cómo verificar la interfaz

Los tests no cubren el dibujo. Abrir la aplicación en un `Xvfb` propio, manejarla
con `xdotool`, capturar con `scrot` y **mirar** las capturas. Dar foco con
`xdotool windowfocus` (no hay gestor de ventanas) y aislar `XDG_DATA_HOME` para
no tocar la configuración real.

---

# Análisis general y plan de mejoras

## Diagnóstico

**Fortalezas.** Núcleo físico aislado y probado contra referencias; tres cónicas;
2D, 3D, animación y predicciones; dos idiomas; guías de uso.

**Debilidades.**

| Área | Problema |
|---|---|
| Aprendizaje | Muestra resultados, pero no explica **por qué** cambian. No se pueden comparar dos órbitas. |
| Interacción | El dibujo se mira, no se manipula: todo se edita con números. |
| Persistencia | Solo se recuerda el idioma. Se pierde la órbita al cerrar. |
| Pruebas | La interfaz se revisa a mano. Nadie la ha abierto en Windows ni en Wayland. |
| Distribución | Sin *releases*; los binarios de CI caducan y piden iniciar sesión. |
| Mantenimiento | `ui/widgets.rs` y `renderer3d.rs` rondan las 500 líneas. Textos en pares: un tercer idioma obliga a tocar cada llamada. |
| Compatibilidad | Necesita OpenGL 2.0; puede no arrancar en máquinas virtuales sin controlador gráfico. |

## La idea diferencial: una órbita, cuatro espacios enlazados

Casi todas las herramientas enseñan solo la **posición**. OrbitCalc puede mostrar
la misma órbita a la vez en cuatro representaciones sincronizadas, donde mover
algo en una mueve las otras:

1. **Posición**: la vista actual.
2. **Velocidad**: el *hodógrafo*. La punta del vector velocidad recorre siempre una
   circunferencia de radio `μ/h` centrada en `(0, eμ/h)`. El origen queda dentro
   (elipse), encima (parábola) o fuera (hipérbola).
3. **Energía**: el potencial efectivo `h²/2r² − μ/r` con la recta `ε`. La nave
   rebota entre periapsis y apoapsis como una bola en un valle.
4. **Tiempo**: áreas barridas en intervalos iguales (`dA/dt = h/2`) y curvas de
   `r(t)` y `v(t)`.

Los cuatro salen de funciones que ya existen; el coste es sobre todo dibujo.

## Versiones

**La 0.4 necesita la fase G** (decidido por el usuario el 2027-01-01). No
publicar la 0.4.0 sin ella. Los números entre paréntesis de cada fase son el
plan original.

## Fases

Esfuerzo relativo: **P** pequeño, **M** medio, **G** grande. No empezar una fase
sin cerrar y verificar la anterior.

### Fase A: consolidar (0.2.x)

| Mejora | Esf. | Hecho cuando |
|---|---|---|
| Probar en Windows y Wayland con hardware real | P | Queda anotado en `PROJECT_STATUS.md`. |
| *Release* 0.2.0 con binarios y sumas SHA-256 | P | Se descarga sin iniciar sesión. |
| Caché de compilación en CI (hoy unos 12 min) | P | La CI baja de forma medible. |
| Guardar parámetros, vista e idioma; exportar e importar órbitas (`serde`) | M | Ida y vuelta probada; un archivo inválido da un error claro. |
| Órbitas de ejemplo: LEO, GEO, Molniya, heliosíncrona, escape | P | Cada una carga y tiene un test de sus cifras. |
| Prueba de humo de la interfaz en CI (`Xvfb`, arrancar y capturar) | M | Falla si la aplicación no llega a dibujar. |
| Dividir `widgets.rs` y `renderer3d.rs` | M | Sin cambios de comportamiento. |

### Predicciones

**Hecho:** estado en un tiempo futuro, próximos ápsides, nodos e impacto, cruce
de una altitud y tabla CSV (`models/prediction.rs`). Es exacto para dos cuerpos;
un satélite real se desvía.

| Siguiente | Esf. | Hecho cuando |
|---|---|---|
| Marcar en el dibujo la posición futura | P | Coincide con «Ver en el simulador». |
| Fecha y hora de referencia: «el día X a las Y» en vez de «dentro de» | M | Test con intervalos que cruzan día, mes y año. |
| Pasos sobre un punto del suelo (junto a la traza, fase E) | G | Comparado con un caso publicado. |
| Deriva J2 opcional (fase F) | M | Aprobada por el usuario; apagada no cambia nada. |

### Fase B: entender (0.3)

| Mejora | Esf. | Hecho cuando |
|---|---|---|
| **Hodógrafo** sincronizado con la nave | M | Test: las velocidades caen en la circunferencia. |
| **Diagrama de potencial efectivo** | M | Los cortes con `ε` coinciden con `rp` y `ra`. |
| **Segunda ley**: sectores de igual tiempo | P | Test: las áreas son iguales. |
| **Órbita fantasma**: fijar una y comparar, con diferencias | M | Muestra Δ de periodo, energía y ápsides. |
| **«¿Por qué cambió?»**: una frase generada por reglas, no por IA. Ej.: «`a` se duplicó, así que el periodo creció 2^1.5 = 2.83 veces» | M | Cada regla tiene test en los dos idiomas. |

### Fase C: manipular (0.4)

| Mejora | Esf. | Hecho cuando |
|---|---|---|
| **Vector de estado a elementos** (`r, v → orbit`). Habilita el resto | M | Ida y vuelta en los casos singulares y ejemplo de libro. |
| **Arrastrar en el dibujo** periapsis, apoapsis y nave | M | La órbita sigue al puntero sin saltos. |
| **Lanzar la nave**: estirar el vector velocidad y ver la órbita resultante | M | Al soltar, los elementos coinciden con los calculados. |
| Maniobras impulsivas encadenadas con presupuesto de Δv | G | Deshacer y rehacer; Δv total correcto. |
| Asistente de transferencia de Hohmann y bielíptica | M | Δv y tiempo contra ejemplos publicados. |

### Fase D: enseñar (0.5)

| Mejora | Esf. | Hecho cuando |
|---|---|---|
| **Desarrollo paso a paso**: fórmula, sustitución con números y unidades, resultado | M | El resultado coincide con el de `models/`. |
| **Retos verificables** sin conexión: «llega a GEO con menos de X m/s», «intercepta este punto» | G | El programa comprueba la solución; cada reto tiene una solución en los tests. |
| Modo profesor: ejercicios con datos aleatorios reproducibles por semilla | M | La misma semilla da el mismo ejercicio y su clave. |
| Exportar informe (Markdown) y figura (PNG/SVG) | M | Incluye datos, fórmulas y dibujo. |
| **Código de órbita**: una cadena corta para compartir en clase | P | Pegarla reproduce la órbita exacta. |

### Fase E: llegar más lejos (0.6)

| Mejora | Esf. | Hecho cuando |
|---|---|---|
| **Versión web** (WASM) en GitHub Pages, con la órbita en la URL | M | Funciona sin instalar nada. |
| **Traza sobre el suelo**, usando la rotación del cuerpo | M | GEO queda fija; LEO se desplaza hacia el oeste en cada vuelta. |
| Accesibilidad: teclado completo, tema claro, paleta apta para daltonismo, escalado | M | Se usa sin ratón. |
| Tercer idioma con catálogo de textos | M | Añadirlo no exige tocar la interfaz. |

### Fase F: más física (1.x, requiere decisión)

Sale del modelo de dos cuerpos que fijó la especificación de la 0.1. **Aprobada
por el usuario el 2027-01-01.**

- Deriva secular por J2 (explica las órbitas heliosíncronas y Molniya).
- Arrastre atmosférico simplificado y tiempo de decaimiento.
- Problema restringido de tres cuerpos y puntos de Lagrange.
- Transferencias interplanetarias (Lambert).

Cada modelo nuevo debe poder activarse y desactivarse, mostrar sus límites y no
alterar los resultados keplerianos cuando está apagado.

### Fase G: laboratorio de objetos reales (0.7)

Buscar un objeto real (por ejemplo, un asteroide que pasará cerca de la Tierra),
cargar los datos publicados y seguir su trayectoria en tiempo real. Pedida por el
usuario el 2027-01-01.

**Fuentes** (públicas y sin clave; respuestas comprobadas el 2027-01-01):

| Servicio de JPL | Da |
|---|---|
| [CAD](https://ssd-api.jpl.nasa.gov/doc/cad.html) | Acercamientos a la Tierra: fecha, distancia y velocidad relativa. |
| [SBDB](https://ssd-api.jpl.nasa.gov/doc/sbdb.html) | Ficha de un asteroide o cometa y sus elementos heliocéntricos con época. |
| [Horizons](https://ssd-api.jpl.nasa.gov/doc/horizons.html) | Posición y velocidad en cualquier fecha, respecto del Sol o de la Tierra, ya con las perturbaciones. |

**Dos trayectorias, siempre rotuladas.** La *publicada* (tabla de Horizons,
interpolada) es la que se sigue en tiempo real. La *predicha* sale de las cónicas
de OrbitCalc a partir del estado en una fecha. La diferencia entre ambas es el
experimento: cerca de la Tierra un asteroide sigue, respecto de ella, casi una
hipérbola, y lejos deja de valer porque manda el Sol. Así no hace falta integrar
N cuerpos.

| Paso | Mejora | Esf. | Hecho cuando |
|---|---|---|---|
| G1 | **Épocas y marcos**: fecha juliana, UTC y TDB; eclíptica y ecuador J2000 | M | Conversiones contra valores publicados por JPL. |
| G2 | **Importar un archivo de Horizons** (sin red) como trayectoria | M | Un archivo real guardado en `tests/` se lee; uno dañado da un error claro. |
| G3 | **Buscar en la app**: próximos acercamientos y búsqueda por nombre (CAD, SBDB, Horizons) | G | Los tests usan respuestas grabadas; sin conexión hay un error claro y lo guardado sigue funcionando. |
| G4 | **Seguir en tiempo real**: reloj, fecha elegible, distancia, velocidad y cuenta atrás al punto más cercano | M | Apophis el 13-04-2029 coincide con Horizons en distancia y hora. |
| G5 | **Predicho contra publicado**: las dos curvas y el error a lo largo del tiempo | M | El error es cero en la época de partida y coincide con un cálculo externo en otras fechas. |
| G6 | Escena heliocéntrica: Tierra, objeto y Sol juntos | G | Las posiciones coinciden con Horizons en tres fechas. |

**Requiere antes:** *vector de estado a elementos* (fase C) y *fecha de
referencia* (Predicciones). G5 reutiliza la *órbita fantasma* (fase B).

**Reglas propias de esta fase:**

- La red solo se usa cuando el usuario lo pide; el resto de la aplicación sigue
  funcionando sin conexión. Una petición a la vez.
- Cada dato muestra su fuente, fecha de consulta y época.
- Seguir en tiempo real puede redibujar una vez por segundo. Es la única
  excepción, junto a la animación, a «en reposo no redibuja».
- Es una herramienta educativa: no calcula probabilidades de impacto ni sirve de
  alerta.
- La versión web (fase E) no puede consultar estos servicios directamente (no
  autorizan peticiones desde otra página); allí valdría la importación de G2.

**Fuera de esta fase:** satélites artificiales (TLE de CelesTrak), que necesitan
el modelo SGP4, y el cálculo propio de perturbaciones (fase F).

### Fases H, I y J: aprender, cohetería y retos (propuesta)

Pedidas y aprobadas por el usuario el 2027-01-01. Hechos H1 y H2; **no seguir con
H3 sin su visto bueno a la lección piloto.** Detalle, fuentes, licencias y orden en [`docs/PROPUESTA.md`](docs/PROPUESTA.md).

| Fase | Contenido |
|---|---|
| H: Aprender | Lecciones por módulos casi desde cero, con deducciones, figuras interactivas y preguntas. |
| I: Cohetería | Simulador de ascenso de masa puntual: etapas, atmósfera 1976, guiado y pérdidas, verificado con el caso 17 de NESC. |
| J: Retos | Niveles, progreso, pistas, medallas y familias nuevas. |

**Reglas legales** (pedidas por el usuario el 2027-01-01):

- Nada ajeno sin licencia que lo permita. OpenStax no se copia ni se enlaza.
- No escribir «según la NASA» ni usar sus logotipos; los datos se citan por
  servicio o informe. No versionar los datos de NESC.
- Al cambiar dependencias, ejecutar `python3 -I scripts/licenses.py` (la CI lo
  comprueba). Todo programa distribuido lleva esos avisos.
- El simulador de ascenso no incluye nada de apuntado ni guiado de armas.

## Orden recomendado

1. Fase A, sobre todo guardar órbitas y publicar la *release*.
2. Hodógrafo y potencial efectivo: mucho valor por poco coste.
3. Vector de estado a elementos, y con él arrastrar y lanzar la nave.
4. Laboratorio (fase G): fecha de referencia, G1 y G2, y después G3 a G5.
5. Versión web: multiplica quién puede probarlo.

## Riesgos

- **Saturar la pantalla.** Los cuatro espacios deben poder ocultarse; por
  defecto, como mucho dos.
- **Arrastre ambiguo.** Muchas órbitas pasan por un punto: fijar qué se conserva
  en cada gesto y decirlo en pantalla.
- **Confundir modelo y realidad.** Rotular siempre qué supuestos están activos.
