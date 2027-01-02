# Propuesta: aprender, retos y cohetería

Estado: **aprobada** el 2027-01-01. Hechos H1 y H2 (formato de lección, fórmulas
y lección piloto); el resto espera el visto bueno de la piloto.

Tres partes que comparten una misma base: cada concepto se explica, se calcula con
el mismo código que usa la aplicación, se experimenta y se comprueba con un reto.

```
Aprender  ──►  figura interactiva  ──►  preguntas  ──►  reto
    ▲                  │                                  │
    └──── pistas ──────┴── physics/ (un solo cálculo) ◄───┘
```

## 1. Rigor

Reglas para todo el contenido y todo modelo nuevo:

1. Cada fórmula declara sus **supuestos** y dónde deja de valer.
2. Cada resultado importante se **deduce**, no solo se enuncia.
3. Los números de los ejemplos **no se escriben a mano**: los calcula `physics/`,
   y un test los compara con un valor obtenido fuera de la biblioteca.
4. Cada lección cita su fuente (obra y sección) para poder cotejarla.
5. Una lección no se da por buena hasta que **una persona la revise**. Lo redacta
   una IA, que puede equivocarse con aplomo; los tests cubren las cifras, no el
   razonamiento. Cada lección muestra «revisada» o «sin revisar».

## 2. Fuentes y licencias

OrbitCalc es Apache 2.0. Las ecuaciones y los hechos físicos no tienen dueño; la
redacción, las figuras y los ejercicios de un libro, sí. La regla es no
incorporar **nada** ajeno cuya licencia no lo permita claramente.

| Fuente | Uso |
|---|---|
| OpenStax (hoy CC BY-NC-SA y con veto a su uso con IA) | **Ninguno**: ni texto ni enlace. |
| Curtis; Vallado; Bate, Mueller y White; Sutton y Biblarz; Bryson y Ho | Solo citar obra y capítulo. Nada copiado. |
| Atmósfera estándar de EE. UU. 1976 | Constantes y tablas de un documento público. |
| Informes de NASA (NTRS) | Cifras, citando el informe por su título y número. Sin logotipos ni «según la NASA», que su página prohíbe en productos de IA. |
| Casos de verificación NESC | La página no declara licencia: **no se copian al repositorio**. La prueba los lee de una carpeta que cada uno descarga, y si no está, se omite. |

Sin nombres ni cifras de cohetes comerciales. Todo programa que se distribuya
lleva `THIRD_PARTY_LICENSES.txt`.

**Alcance del simulador.** Es material educativo de manual: ascenso a órbita de
masa puntual. No incluirá guiado hacia un objetivo en el suelo, predicción de
puntos de impacto para apuntar ni nada propio de un arma, que puede caer bajo
control de exportaciones.

## 3. Sección «Aprender»

### Módulos

Casi desde cero: se da por sabida la aritmética. Cada módulo exige los anteriores,
pero una prueba de entrada permite saltarlos.

| Módulo | Contenido | Lecciones |
|---|---|---|
| **0. Herramientas** | Unidades y análisis dimensional, cifras significativas, despejar, funciones, trigonometría, vectores, producto escalar y vectorial | 7 |
| **1. Cambio y acumulación** | Derivada como ritmo, integral como suma, ecuaciones diferenciales, Euler y Runge-Kutta | 5 |
| **2. Mecánica** | Cinemática, leyes de Newton, trabajo y energía, cantidad de movimiento, momento angular, marcos que giran | 7 |
| **3. Gravitación** | Ley universal, campo y potencial, teorema de las capas, problema de dos cuerpos | 4 |
| **4. Órbitas** | Ecuación de la órbita, cónicas, leyes de Kepler deducidas, vis-viva, elementos, ecuación de Kepler | 7 |
| **5. Maniobras** | Δv, Hohmann, bielíptica, cambio de plano, fase y encuentro, Lambert | 6 |
| **6. Propulsión** | Ecuación del cohete, empuje, impulso específico, tobera, etapas y su reparto óptimo | 6 |
| **7. Atmósfera** | Hidrostática, atmósfera estándar, resistencia, número de Mach, presión dinámica | 4 |
| **8. Ascenso** | Ecuaciones del movimiento, giro gravitatorio, pérdidas, rotación terrestre, acimut de lanzamiento | 5 |
| **9. Mundo real** | J2, decaimiento, reentrada (Allen y Eggers), trayectorias interplanetarias | 4 |

### Forma de una lección

1. Qué vas a poder hacer al terminar, y qué necesitas antes.
2. Una pregunta o situación que motive.
3. Explicación y **deducción** paso a paso (plegable).
4. Ejemplo resuelto, calculado por la aplicación.
5. **Figura interactiva**: mover un valor y ver qué cambia (reutiliza las vistas
   y gráficas que ya existen).
6. Errores frecuentes.
7. Preguntas: conceptuales, numéricas con semilla y de predicción («antes de
   mover el control, ¿qué pasará?»).
8. Lectura adicional, con capítulo.

Se guarda el progreso. Hoy no se guarda el de retos ni el de ejercicios.

### Cómo se implementa

- **Contenido como datos**, no como código: un archivo por lección en
  `content/<idioma>/m06/l01.md`, incluido en el binario con `include_str!`
  (funciona sin conexión y en la web). Marcado mínimo propio: títulos, párrafos,
  listas, fórmulas y bloques `::figura`, `::ejemplo`, `::pregunta`.
- `models/lesson.rs`: lee y valida el formato. Un test recorre todas las
  lecciones: bloques conocidos, fórmulas que se pueden dibujar, prerrequisitos sin
  ciclos, mismas preguntas en todos los idiomas.
- `visualization/math.rs`: **fórmulas**. `egui` no tiene LaTeX y a su fuente le
  faltan símbolos. Propongo un compositor pequeño (fracciones, raíces, índices,
  vectores, integrales), sin dependencias nuevas. Es el mayor riesgo técnico, así
  que va primero.
- `ui/learn/`: índice de módulos, lector y preguntas.

### Idiomas

La regla actual pide inglés y español en todo texto visible, y un catálogo
portugués. Unas 55 lecciones por tres idiomas es demasiado para revisarlo bien.
**Propuesta:** lecciones en español e inglés; en portugués, la interfaz sigue
traducida y las lecciones se muestran en inglés con un aviso. Requiere tu visto
bueno, porque relaja una regla del proyecto.

## 4. Cohetería y simulación de despegues

### Modelo

Masa puntual con tres grados de libertad, integrada en un marco inercial con
centro en la Tierra:

```
dr/dt = v
dv/dt = g(r) + (F/m)·û − ½·ρ·C_D(M)·A·|v_rel|·v_rel / m
dm/dt = −F_vac / (Isp_vac · g0)

F     = F_vac − p(h)·A_e          empuje según la presión exterior
v_rel = v − ω × r                 la atmósfera gira con la Tierra
g(r)  = gravedad central, con J2 opcional
```

- **Vehículo:** etapas (masa seca, propelente, empuje, Isp en vacío, área de
  salida), carga útil, cofia, área de referencia y `C_D` según Mach.
- **Guiado**, a elegir y editable: subida vertical, inclinación inicial y giro
  gravitatorio; en la etapa superior, ley de tangente lineal (óptima solo con
  gravedad uniforme y sin atmósfera, y así se dirá); apagado, planeo y
  circularización.
- **Integrador:** Runge-Kutta 4(5) de paso adaptable (Dormand-Prince), con
  detección exacta de eventos: fin de combustión, separación, máxima presión
  dinámica, impacto.
- **Pérdidas**, que es lo que enseña: gravedad, resistencia, presión y dirección.
  Su suma con la velocidad ganada debe dar el Δv ideal. Ese balance es además una
  prueba interna del integrador.
- **Al apagar**, el estado pasa a elementos orbitales y se puede abrir en el
  simulador actual.

**Fuera del modelo, y visible en pantalla:** actitud y momentos (no hay seis
grados de libertad), viento, sustentación, cargas estructurales, chapoteo del
propelente y diseño térmico. Es educativo: no sirve para diseñar ni operar un
cohete real.

### Verificación

| Prueba | Contra qué |
|---|---|
| Sin gravedad ni aire | Ecuación del cohete de Tsiolkovsky, solución exacta |
| Vertical, gravedad uniforme, sin aire | Solución analítica |
| Orden de convergencia | Reducir el paso reduce el error como dice el método |
| Atmósfera, 0 a 86 km | Tablas de la atmósfera estándar 1976 |
| Planeo sin empuje | El módulo kepleriano de OrbitCalc |
| Dos etapas, 200 s | **Caso 17 de NESC** (descargado aparte) |

Sobre el caso 17: publica el modelo del cohete y tres trayectorias. Dos
coinciden a unos 7 m de altitud a los 200 s; la tercera difiere unos 17 km, así
que se comparará con las dos primeras. El cohete real del caso gira por sus
propios momentos, cosa que una masa puntual no calcula: la prueba tomará la
**actitud de la referencia** y comprobará fuerzas, atmósfera, gravedad, masa y
marcos. La tolerancia se fijará al medir y se publicará.

Vehículos de ejemplo: el de NESC, cohetes didácticos declarados como inventados y
el Saturno V con las cifras del informe de evaluación de vuelo AS-506. No se
usarán cifras de cohetes comerciales sin fuente oficial.

### Interfaz

Página **Lanzamiento**: diseñar el cohete, elegir sitio y guiado, y volarlo con
reloj y pausa; trayectoria sobre la Tierra; gráficas de altitud, velocidad,
masa, presión dinámica y aceleración; presupuesto de pérdidas; comparación de dos
vuelos.

Archivos: `physics/atmosphere76.rs`, `physics/rocket.rs`, `physics/ode.rs`,
`models/ascent.rs`, `ui/launch/`. La tabla de densidad actual sigue sirviendo por
encima de 86 km.

## 5. Retos

Hoy hay cinco, sin niveles, sin pistas, sin progreso y con resultado de sí o no.

| Mejora | Detalle |
|---|---|
| **Niveles por módulo** | Cada reto dice qué lecciones necesita. |
| **Progreso guardado** | Resueltos, intentos y mejor marca. |
| **Tres medallas** | Cumplir el objetivo; dentro del presupuesto; cerca del óptimo. |
| **Predice primero** | Estimar Δv o tiempo antes de volar, y comparar. |
| **Pistas por grados** | Idea, ecuación y planteamiento. Cada una enlaza a su lección. |
| **Informe al terminar** | En qué se fue el Δv y cuál era la solución óptima. |
| **Variantes** | Mismos retos con datos nuevos por semilla. |
| **Familias nuevas** | Transferencias, encuentro, cambio de plano, cuándo conviene la bielíptica, reparto de etapas, poner en órbita, corredor de reentrada. |

Cada reto, y cada variante generada, debe tener en los tests una solución que lo
supere. Los ejercicios (hoy cuatro tipos) pasan a ser generadores por lección.

## 6. Orden de trabajo

Esfuerzo relativo: **P**, **M**, **G**. Cada paso se cierra y se revisa antes del
siguiente.

| Paso | Entrega | Esf. | Hecho cuando |
|---|---|---|---|
| H1 | Compositor de fórmulas y formato de lección | M | Las fórmulas de los módulos 4 y 6 se ven bien en captura. |
| H2 | **Lección piloto**: ecuación del cohete | P | La apruebas en profundidad y tono. |
| H3 | Módulo 6 completo, con progreso | M | Revisado por una persona. |
| I1 | Atmósfera 1976, integrador y cohete vertical | M | Pasan las pruebas analíticas y las tablas. |
| I2 | Ascenso 2D y 3D, guiado y pérdidas | G | El balance de Δv cierra. |
| I3 | Caso 17 de NESC | M | Dentro de la tolerancia publicada. |
| I4 | Página Lanzamiento | G | Se puede poner en órbita un cohete de ejemplo. |
| J1 | Progreso, medallas y pistas | M | Los cinco retos actuales usan el sistema. |
| J2 | Retos de cohetería y familias nuevas | M | Cada uno con solución en los tests. |
| H4 | Módulos 0 a 5 y 7 a 9, uno por entrega | G | Cada uno revisado. |

La lección piloto va al principio a propósito: si la profundidad o el tono no son
lo que buscas, se corrige antes de escribir cincuenta más.

## 7. Decisiones tomadas

1. Lecciones en español e inglés; en portugués, la interfaz traducida y las
   lecciones en inglés con un aviso.
2. Las revisa el responsable del proyecto.
3. Primero la lección piloto.
4. El simulador de ascenso queda aprobado.
