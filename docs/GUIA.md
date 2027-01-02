# Guía de OrbitCalc

[English version](GUIDE.md)

OrbitCalc calcula y dibuja la órbita de un objeto pequeño (la **nave**) alrededor
de un cuerpo grande (el **cuerpo central**), según la mecánica de Kepler. Tú
describes la órbita con seis números y la aplicación muestra su forma, dónde está
la nave y a qué velocidad se mueve.

## 1. Las pantallas

| Pestaña | Para qué sirve |
|---|---|
| **Simulador** | Cambiar parámetros y ver la órbita al momento. |
| **Parámetros orbitales** | Los mismos campos con una explicación de cada uno, más la masa de la nave. |
| **Cálculos** | Cada resultado con su fórmula. *Valores usados* muestra los números que entraron. |
| **Datos de referencia** | Gravedad, radio, masa y rotación de cada cuerpo, con su fuente. |
| **⚙ Configuración** | Idioma y *Acerca de*. El idioma elegido se recuerda. |

## 2. Cómo usar el simulador

1. Elige el **cuerpo central**. Puedes usar uno propio dando su μ o su masa.
2. Elige cómo dar el tamaño: **semieje mayor** o **periapsis**.
3. Escribe los elementos. Los decimales van con punto: `0.5`, no `0,5`.
4. Mueve el control de **ν** para desplazar la nave.
5. Pulsa **Reproducir** para verla moverse como lo haría en realidad: rápida cerca
   del periapsis y lenta cerca del apoapsis. El control de al lado indica cuántos
   segundos de órbita pasan por cada segundo real (`×1000` por defecto). En
   parábolas e hipérbolas se detiene al alejarse; vuelve a pulsar para repetir el
   paso. La animación se pausa si cambias de pestaña.

Si un valor no es válido, aparece un mensaje rojo bajo el campo y no se dibuja
ninguna órbita hasta corregirlo. *Restablecer parámetros* vuelve al ejemplo
inicial.

### Lo que se guarda y los archivos de órbita

Al volver a abrir se recuperan la última órbita válida, la vista 2D o 3D, su
dirección y sus capas, la velocidad de animación y el idioma. El zoom y el
desplazamiento no.

Arriba en el simulador, *Ejemplos* carga una órbita conocida y
*Archivo de órbita…* exporta la órbita a un archivo JSON o la importa. Escribe
la ruta completa; `~/` es tu carpeta personal. Nunca se sobrescribe un archivo
que no sea una órbita.

## 3. Los seis elementos orbitales

| Elemento | Qué controla | Cómo leerlo |
|---|---|---|
| **a**, semieje mayor | El tamaño. | Mitad del eje largo de la elipse. Más grande: órbita más grande y periodo más largo. Negativo en hipérbolas. |
| **e**, excentricidad | La forma. | `0` círculo · entre 0 y 1 elipse, más alargada cuanto mayor · `1` parábola · más de 1 hipérbola. |
| **i**, inclinación | La inclinación del plano orbital. | `0°` sobre el ecuador · `90°` polar · más de 90° gira al revés que el cuerpo. |
| **Ω**, nodo ascendente | Hacia dónde está girado ese plano. | Dónde cruza la órbita el plano de referencia yendo hacia el norte. |
| **ω**, argumento del periapsis | Hacia dónde apunta la órbita dentro de su plano. | Ángulo desde el nodo ascendente hasta el punto más cercano. |
| **ν**, anomalía verdadera | Dónde está la nave ahora. | `0°` en el periapsis · `180°` en el apoapsis. |

La vista **2D** muestra el **plano de la órbita visto de frente**. Por eso `i`,
`Ω` y `ω` no cambian ese dibujo: orientan el plano en el espacio, pero no cambian
su forma. Para ver su efecto usa la vista **3D** (sección 5).

## 4. Cómo interpretar el dibujo 2D

| Lo que ves | Qué es |
|---|---|
| Curva azul | La trayectoria. Las puntas de flecha indican el sentido del movimiento. |
| Círculo azul con cruz blanca | El cuerpo central, que está en un **foco**, no en el centro. Se dibuja a escala; si es demasiado pequeño se marca con un punto y lo indica. |
| Punto naranja | La nave. |
| Línea naranja **r** | Distancia del centro del cuerpo a la nave. |
| Flecha roja **v** | Dirección de la velocidad. Su largo es fijo: el valor está en la etiqueta. |
| Arco **ν** | Ángulo desde el periapsis hasta la nave. |
| Rombos verdes | **Periapsis** (punto más cercano) y **apoapsis** (más lejano). |
| Cruz gris «centro» | El centro geométrico de la elipse. |
| «foco vacío» | El segundo foco de la elipse, donde no hay nada. |
| Líneas discontinuas | Ejes mayor (**a**) y menor (**b**). En hipérbolas, las asíntotas: las rectas a las que la trayectoria se acerca sin tocarlas. |
| Barra inferior | La escala, en km. |

En una órbita **circular** no hay periapsis ni apoapsis: solo se marca `ν = 0`.

### Mover la vista

- **Arrastrar**: desplazar.
- **Rueda**, o botones `+` y `−`: acercar y alejar.
- **Doble clic** o *Reencuadrar*: volver a ajustar.

Mientras no muevas la vista, se ajusta sola a la órbita. Cuando la mueves, la
escala queda fija, y así puedes comparar dos órbitas cambiando un valor.

Las casillas superiores ocultan líneas de referencia, etiquetas, radio vector o
velocidad. Las etiquetas se apartan de líneas y marcas cuando pueden; la que no
tiene sitio se oculta sola.

### Lanzar la nave

En la vista 2D, arrastra la punta de la flecha roja de velocidad (la casilla
*Velocidad* debe estar marcada). La nave se queda donde está y recibe la
velocidad nueva: la longitud de la flecha es la rapidez y su dirección, la del
movimiento. Mientras arrastras se dibuja en rojo la órbita resultante, con su
velocidad, el cambio `Δv`, la excentricidad y los ápsides, y avisa si choca con
la superficie.

Suelta para aplicar, o pulsa `Esc` para cancelar. Entonces la vista gira para que
el nuevo periapsis quede a la derecha. *Deshacer arrastre*, a la izquierda,
vuelve atrás un lanzamiento. Si fijas la órbita antes, sigue en pantalla para
comparar.

### Mover puntos de la órbita

También en la vista 2D, arrastra:

| Punto | Qué cambia | Qué se conserva |
|---|---|---|
| Nave | `ν` | La órbita |
| Periapsis | Tamaño y `e` | Apoapsis, plano, `ν` (las abiertas conservan `e`) |
| Apoapsis | Tamaño y `e` | Periapsis, plano, `ν` |

El dibujo no cambia de escala mientras arrastras. `Esc` cancela, y *Deshacer
arrastre* vuelve un cambio atrás. Un círculo no tiene ápsides que agarrar.

### Sin ratón

En el simulador, sin ningún control seleccionado: `Z` `X` bajan o suben el
periapsis, `C` `V` el apoapsis, `K` `I` lanzan más despacio o más rápido, `J`
`L` giran la velocidad, coma y punto mueven la nave. Los pasos son de 1 % o 1°,
diez veces mayores con `Mayús`, y *Deshacer arrastre* deshace toda la serie. La
lista está en *Teclado*, a la izquierda.

### Áreas iguales

Marca *Áreas iguales* (vista 2D) para ver la segunda ley de Kepler. La órbita se
corta en 12 sectores que duran lo mismo, así que todos tienen la misma área,
`h·Δt/2`: cortos y anchos cerca del periapsis, largos y estrechos cerca del
apoapsis. El sector donde está la nave se ve más claro. En una órbita abierta
solo se reparte el paso hasta cinco radios de periapsis.

### Hodógrafo y potencial efectivo

Márcalos en *Ver además*; los dos siguen a la nave.

- **Hodógrafo:** el vector velocidad dibujado desde un origen fijo. Su punta
  siempre está en una circunferencia de radio `μ/h` con centro a `eμ/h` del
  origen. El origen queda dentro en una elipse, encima en una parábola y fuera
  en una hipérbola, que solo recorre el arco resaltado.
- **Potencial efectivo:** la curva `h²/2r² − μ/r` y la recta de energía `ε`. El
  radio solo puede estar donde la curva queda bajo la recta, así que se cortan
  en el periapsis y el apoapsis. La distancia vertical es la energía cinética
  radial.

### Comparar dos órbitas

Pulsa **Fijar esta órbita**, bajo los resultados, y cambia lo que quieras. La
órbita fijada sigue en el dibujo, en trazos, en 2D y en 3D. El panel muestra las
diferencias (actual menos fijada) y, en *¿Por qué cambió?*, frases que dicen qué
cambio causó cada efecto. Salen de reglas fijas, no de una IA. **Quitar** la
elimina. La órbita fijada se recuerda entre sesiones.

En la vista 2D, una órbita fijada en otro plano se ve proyectada; el rótulo dice
cuánto está inclinada.

## 5. La vista 3D

Se activa con **2D / 3D**, encima del dibujo. Muestra la órbita en el
**sistema de referencia**, con el cuerpo central en el origen.

| Lo que ves | Qué es |
|---|---|
| Anillos y radios grises | El **plano de referencia** (el ecuador, o la eclíptica para el Sol). |
| Ejes **X, Y, Z** | `X` es la dirección de referencia; `Z` es perpendicular al plano. |
| Relleno azul tenue | El plano de la órbita (solo en órbitas cerradas). |
| Curva más oscura | La parte de la órbita que está **por debajo** del plano de referencia. |
| Curva muy tenue | La parte oculta **detrás** del cuerpo central. |
| Línea morada | **Línea de nodos**, donde se cortan los dos planos. |
| Nodo ascendente / descendente | Donde la nave cruza el plano hacia el norte / hacia el sur. |
| Arco **Ω** | En el plano de referencia, desde `X` hasta el nodo ascendente. |
| Arco **ω** | En el plano orbital, desde el nodo ascendente hasta el periapsis. |
| Arco **ν** | En el plano orbital, desde el periapsis hasta la nave. |
| Arco **i** y flecha **h** | `h` es perpendicular a la órbita; `i` es cuánto se aparta de `Z`. |

**Moverse:** arrastra para girar; arrastra con el botón derecho (o con Mayús)
para desplazar; la rueda acerca y aleja; doble clic restablece.

**Vistas:** *Isométrica*, *Superior* (desde `Z`), *Frontal*, *Lateral* y *De
frente al plano*, que coincide en forma con la vista 2D.

La proyección es **ortográfica**: no hay perspectiva, así que las líneas
paralelas siguen paralelas. Los ángulos y longitudes solo se ven sin deformar
cuando su plano está de frente. Los valores exactos son los de los campos.

Experimentos: cambia `i` y mira cómo se levanta el plano; cambia `Ω` y mira
girar la línea de nodos; cambia `ω` y mira girar la elipse dentro de su plano.

## 6. Cómo interpretar los resultados

| Resultado | Significado |
|---|---|
| **Periapsis / apoapsis** | Distancias mínima y máxima **al centro** del cuerpo. |
| **Radio** | Distancia actual al centro. |
| **Altitud** | Radio menos el radio del cuerpo. Negativa significa bajo la superficie. |
| **Velocidad** | Mayor cerca del periapsis, menor en el apoapsis. |
| **Velocidad circular** | La que haría circular la órbita a esa distancia. |
| **Velocidad de escape** | Con esa velocidad o más, la nave no regresa. |
| **Energía específica ε** | Energía por kilogramo. Negativa: órbita cerrada. Cero: parábola. Positiva: escapa. |
| **Momento angular h** | Se mantiene constante en toda la órbita. |
| **Ángulo de trayectoria γ** | Cuánto sube (positivo) o baja (negativo) respecto a la horizontal local. |
| **Periodo T** | Tiempo de una vuelta. No existe en parábolas ni hipérbolas. |
| **Anomalía media M** | Avanza a ritmo constante con el tiempo, a diferencia de ν. |
| **Tiempo desde el periapsis** | Cuánto hace que pasó por el punto más cercano. En órbitas abiertas puede ser «tiempo hasta». |

La **masa de la nave** solo afecta a la energía total y al momento angular
orbital. No cambia la trayectoria.

## 7. Predicciones

La pantalla **Predicciones** responde dónde estará la nave y cuándo pasará algo.
Los tiempos se cuentan **desde la posición actual** (la `ν` del simulador), no
son fechas de calendario.

- **¿Dónde estará?** Escribe un tiempo y elige la unidad. *X, Y, Z* y los ángulos
  están en el sistema de referencia de la vista 3D. El *ángulo desde X* no es la
  longitud geográfica: no se tiene en cuenta que el cuerpo gira. *Ver en el
  simulador* lleva la nave a ese punto. *Marcar este punto en el dibujo* dibuja
  ahí un anillo, que va siempre ese tiempo por delante de la nave.
- **¿Qué ocurrirá?** El próximo periapsis, apoapsis, cruce de nodos e impacto. Si
  hay impacto, no se anuncia nada posterior.
- **¿Cuándo llegará?** Las próximas veces que cruza una altitud.
- **Tabla:** el estado a intervalos iguales; *Copiar como CSV* la lleva a una
  hoja de cálculo.

Son exactas para el modelo de dos cuerpos. Un satélite real se aparta cada vez
más: úsalas para aprender y estimar, no para seguir o maniobrar un satélite.

## 8. Avisos

- **Chocaría con el cuerpo:** el periapsis está bajo la superficie.
- **Periapsis no definido:** la órbita es circular, así que `ω` y `ν` se miden
  desde un origen arbitrario.
- **Nodo ascendente no definido:** la órbita es ecuatorial, así que `Ω` es
  arbitrario.

## 9. Ejemplos para probar

Con la Tierra como cuerpo central:

| Caso | a (km) | e | Qué observar |
|---|---|---|---|
| Órbita baja (400 km) | 6778.137 | 0 | Periodo de unos 92.6 min a 7.67 km/s. |
| Geoestacionaria | 42164.17 | 0 | Periodo de 23 h 56 min 04 s, un día sideral. |
| Elipse | 12000 | 0.3 | Periapsis 8400 km, apoapsis 15600 km. Mueve ν y mira cómo cambia la velocidad. |
| Hipérbola | −15000 | 1.6 | Periapsis 9000 km y energía positiva: la nave escapa. |

Para la **parábola**, cambia a *periapsis*, escribe un radio (por ejemplo 9000)
y pon `e = 1`.

## 10. Límites

Es un modelo ideal de **dos cuerpos**: no incluye achatamiento, atmósfera,
presión de radiación, otros astros ni maniobras. Sirve para aprender y estimar,
no para planificar misiones. Las fórmulas están en el
[README](../README.md#mathematical-foundations).

## Maniobras

Añade maniobras una tras otra. Cada una dice dónde ocurre (este punto,
periapsis, apoapsis o una anomalía verdadera) y su `Δv` a favor del movimiento,
según la normal de la órbita y radial hacia fuera. La tabla muestra cada órbita
resultante y la espera antes de cada maniobra; el `Δv` total se compara con tu
presupuesto. *Deshacer* y *Rehacer* recorren tus cambios.

El *asistente de transferencia* calcula transferencias de Hohmann o bielípticas
entre órbitas circulares del mismo plano, y carga las maniobras.

## Retos y ejercicios

Cada *reto* da una órbita de partida, un objetivo y un límite de `Δv`; el
programa comprueba tus maniobras. Los *ejercicios* salen de un número: el mismo
número da el mismo ejercicio y la misma clave en cualquier equipo. Vale una
respuesta con un error menor del 0.5 %.

## Aprender

La página **Aprender** enseña por módulos. Cada lección tiene una deducción
plegable, un ejemplo resuelto, una figura con controles y preguntas; las que
resuelves se recuerdan. Por ahora hay una lección, sobre la ecuación del cohete.
Una lección marcada como sin revisar no la ha comprobado una persona.

## Paso a paso, códigos e informes

- *Paso a paso*, en la página de Cálculos, muestra cada fórmula con tus números
  y unidades puestos.
- *Compartir…*, en el simulador, da un **código de órbita** de una línea para
  copiar y pegar, y *Exportar informe* escribe un informe en Markdown y una
  figura SVG junto a la ruta indicada. *Guardar dibujo (PNG)* guarda la órbita
  tal como se ve en pantalla.

## Traza sobre el suelo

La página **Traza** dibuja la latitud y longitud del punto que queda bajo la
nave mientras el cuerpo gira (planetas y la Luna). No hay mapa: el meridiano
cero se coloca ahora bajo el eje +X, así que importan la forma y el
desplazamiento entre vueltas, no la longitud absoluta. Una órbita
geoestacionaria ecuatorial es un punto; una órbita baja se desplaza al oeste.

*Pasos sobre un punto* pide latitud, longitud este y elevación mínima, y lista
cuándo la nave está a esa altura sobre el horizonte de ese lugar durante el
tiempo mostrado: cuánto falta para que salga, cuánto dura y cuánto sube. Las
fechas aparecen si la página de Predicciones tiene una. El cuerpo es una esfera
sin atmósfera, y la longitud se cuenta desde el meridiano supuesto arriba.

## Física avanzada

Cada modelo va aparte, dice qué deja fuera y no cambia los resultados
keplerianos del resto de la aplicación.

- **Achatamiento (J2):** cuánto giran el nodo y el periapsis. Explica las
  órbitas heliosíncronas y Molniya. Se puede añadir a la traza y a las
  predicciones; viene desactivado.
- **Rozamiento atmosférico** (solo la Tierra, órbitas elípticas): cuánto tarda
  en caer. Usa una atmósfera media: tómalo como orden de magnitud.
- **Tres cuerpos:** puntos de Lagrange y el movimiento de una partícula en el
  plano de los dos cuerpos grandes.
- **Entre planetas:** una transferencia con fecha de salida y duración (1800 a
  2050): velocidades de exceso, C3 y Δv desde la órbita de espera.

## Idiomas, aspecto y teclado

En **Configuración**: inglés, español o portugués; tema claro u oscuro; colores
aptos para daltonismo; y tamaño. Sin ratón: `Tab` y `Mayús+Tab` recorren los
controles; `Ctrl+Re Pág` y `Ctrl+Av Pág` cambian de página. En el simulador,
sin ningún control seleccionado: `W A S D` mueven o giran la vista, `+` y `−`
acercan o alejan, `0` encuadra, `P` reproduce, coma y punto mueven la nave.
Las teclas que sustituyen al arrastre están en [Sin ratón](#sin-ratón).

## Versión web

Es la misma aplicación en el navegador (necesita WebGL). La dirección de la
página contiene la órbita: cópiala para compartirla. Lo que en el escritorio
usa archivos (exportar, importar, informes) no está; el código de órbita sí.

## Laboratorio: objetos reales

Sigue asteroides y cometas con los datos públicos de JPL. Solo usa la red
cuando lo pides.

1. **Elige un objeto.** «Listar» muestra los que pasan cerca en los próximos
   meses (LD = distancia lunar). O busca por nombre o número, elige la fecha y
   pulsa «Descargar trayectoria».
2. **Seguir:** distancia, velocidad y cuenta atrás al punto más cercano. «Tiempo
   real» sigue el reloj si la tabla cubre el día de hoy.
3. **Predicha y publicada:** desde el instante que elijas, OrbitCalc calcula la
   órbita de dos cuerpos y mide cuánto se aparta de la publicada. El error nace
   en cero y crece porque faltan el Sol (o la Tierra), la Luna y los planetas.
4. **Alrededor del Sol:** Tierra, objeto y Sol juntos.

Lo descargado se guarda y funciona sin conexión. También puedes importar una
tabla de [Horizons](https://ssd.jpl.nasa.gov/horizons/app.html): tipo *Vector
Table*, formato CSV, centro `500@399` (Tierra) o `500@10` (Sol). En la versión
web solo existe la importación, pegando el texto.

Las horas se muestran en UTC (la de los relojes) y TDB (la de JPL), separadas
unos 69 s. Es una herramienta educativa: no calcula probabilidades de impacto ni
sirve de alerta.

En **Predicciones**, «Dar fechas» convierte los «dentro de» en día y hora.
