# Cómo contribuir a OrbitCalc

*[Read in English](CONTRIBUTING.md)*

Gracias por ayudar. Puedes contribuir con o sin un asistente de IA: las reglas y
la revisión son las mismas. Las *issues* y los *pull requests* pueden ir en
español o en inglés.

## Formas de ayudar

- **Probarlo** en [Windows](https://github.com/DammerungEthan/OrbitCalc/issues/1)
  o [Wayland](https://github.com/DammerungEthan/OrbitCalc/issues/2) y contar cómo
  fue. No hace falta programar.
- **Informar de un fallo:** tu sistema, la órbita (expórtala en *Archivo de
  órbita…*), qué esperabas y qué pasó. Una captura ayuda.
- **Mejorar los textos:** las guías de `docs/` o una traducción.
- **Programar:** el plan está en [AGENTS.md](AGENTS.md) y el estado actual en
  [PROJECT_STATUS.md](PROJECT_STATUS.md) (en inglés).

Para algo grande, abre antes una *issue*. La física que salga del problema de dos
cuerpos (J2, arrastre, tres cuerpos, transferencias interplanetarias) necesita la
aprobación del responsable antes de empezar.

## Preparación

Hace falta un [Rust](https://rustup.rs/) estable reciente con la edición 2024.

```sh
git clone https://github.com/DammerungEthan/OrbitCalc.git
cd OrbitCalc
cargo run --release
```

## Antes de un *pull request*

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

La CI ejecuta lo mismo en Linux y Windows, y comprueba en Linux que la ventana se
dibuja (`scripts/smoke.sh`, que necesita Xvfb, scrot y python3).

Si encadenas los tests, por ejemplo con `grep`, se pierde el código de salida; usa
`set -o pipefail`.

## Reglas del código

- `src/physics/` y `src/models/` no dependen de la interfaz. Los cálculos nuevos
  van ahí.
- Cada cálculo nuevo lleva un test con valores obtenidos **fuera** de esta
  biblioteca: un libro, un caso publicado o un cálculo independiente. Di de dónde
  salen.
- SI y radianes dentro; km, grados y kg solo en `models/` y la interfaz.
- Las órbitas se guardan como `(p, e)`; `a < 0` en hipérbolas.
- Todo texto visible va en inglés y español (`Lang::pick`, o `Lang::term` para
  nombres de `models/`). Si solo sabes uno, dilo en el *pull request*.
- Los errores llegan a la interfaz como un tipo de error, no como frases fijas.
- La geometría se dibuja desde las ecuaciones exactas, sin perspectiva.
- En reposo la aplicación no redibuja; solo la animación pide fotogramas.
- La fuente de `egui` no tiene todos los símbolos (`⚙` y `⁻` salen como cuadros).
- No debilites un test para que pase.

## Cambios en la interfaz

Los tests no cubren el dibujo. Abre la aplicación, prueba el cambio en 2D y 3D y
en los dos idiomas, y **míralo**. Añade una captura al *pull request*. Actualiza
`docs/GUIDE.md` y `docs/GUIA.md` si cambió lo que ve el usuario.

## *Pull requests*

- Un tema en cada uno, desde una rama de tu *fork* hacia `main`.
- Mensajes de *commit* en inglés y en imperativo: `Add equal-time sectors`.
- Di qué cambió, por qué, cómo lo comprobaste y qué no pudiste comprobar.
- **Es obligatorio decir si usaste IA** (ver abajo). También en las *issues*.
- Las contribuciones se publican bajo la [licencia Apache 2.0](LICENSE).

## Si usas un asistente de IA

La ayuda de la IA es bienvenida. **El autor eres tú**: respondes de cada línea como
si la hubieras escrito.

**Declararlo es obligatorio.** En el *pull request* o la *issue*, nombra la
herramienta y di qué hizo (código, tests, textos, traducción). Si no usaste
ninguna, escribe «No se usó IA». Un *pull request* sin esta declaración no se
fusiona hasta que se añada.

- Indica a tu herramienta que lea [AGENTS.md](AGENTS.md); muchas lo hacen solas.
- Lee el *diff* completo antes de enviarlo y sé capaz de explicarlo.
- Contrasta fórmulas y valores de los tests con una fuente real. Los asistentes
  pueden inventar cifras y referencias, y un test que copia la salida del propio
  código no demuestra nada.
- Ejecuta tú los comandos de arriba, o lee su salida real. «Debería funcionar» no
  es un resultado.
- Vigila cambios ajenos al tema, dependencias nuevas, tests borrados o relajados y
  código copiado con una licencia incompatible.
- No le des contraseñas ni *tokens*, ni dejes que publique *issues*, comentarios o
  *releases* que no hayas leído.
