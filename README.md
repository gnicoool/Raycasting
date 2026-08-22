## Raycaster - Pacman 3D
**Jackelyn Girón**

Videojuego desarrollado en Rust, implementa logica de renderizado 3D mediante raycasting, renderizado 2D, persecucion de fantasmas y mecanicas inspiradas en Pacman, construido sobre las librerias minifb (ventana y entrada) y rodio (audio).

## Video de demostración (haz click)
[![Video de demostración](Raycasting.png
)](https://youtu.be/aGT8i78qoBQ)

## Descripcion general

El jugador se mueve por un laberinto en primera persona, recolecta pastillas para matar al fantasma que lo persigue, esto habilita la meta, y llega a la meta antes de que se acabe el tiempo. El proyecto incluye dos niveles distintos seleccionables desde una pantalla de bienvenida, un minimapa en tiempo real, musica de fondo, efectos de sonido y sprites animados para las pastillas, el fantasma asustado y la meta.

## Uso de sprites y animacion

- Las texturas de las paredes y columnas se cargan desde archivos PNG y se mapean sobre el laberinto en el renderizado 3D.
- El fantasma, Pacman, las pastillas, la cereza (meta) y las pantallas de bienvenida/exito se dibujan como sprites 2D proyectados sobre la escena 3D usando un buffer de profundidad para ocultarlos detras de las paredes.
- Animacion por hojas de sprites (spritesheet): la pastilla anima 4 frames en una grilla 2x2 con un intervalo de 150 ms, dando el efecto de parpadeo/movimiento.
- Animacion del fantasma asustado: al comerse una pastilla, el fantasma cambia a un sprite animado (deadghost_animado.png) mientras dura el efecto.
- Animacion de la cereza en la meta: parpadea entre dos frames una vez que se cumplen las capturas requeridas, indicando que la meta esta habilitada.
- La pantalla de bienvenida tambien anima los sprites de los fantasmas y de Pacman.

## Cumplimiento de requisitos

- (20 puntos) Camara con movimiento hacia adelante y atras (W/S) y rotacion (A/D).
- (10 puntos) Rotacion de camara con el mouse, unicamente en horizontal, activable/desactivable con la tecla Y.
- (10 puntos) Minimapa en la esquina de la pantalla que muestra la posicion del jugador, el fantasma y las pastillas restantes sobre el layout del laberinto.
- (5 puntos) Musica de fondo.
- (5 puntos adicionales, 10 en total) La musica de fondo es de Taylor Swift.
- (10 puntos) Efectos de sonido: bienvenida, comer pastilla/atrapar fantasma, exito y game over.
- (20 puntos) Animacion de sprites: pastillas animadas en spritesheet, fantasma asustado animado y cereza de goal.
- (5 puntos) Pantalla de bienvenida con menu navegable.
- (10 puntos adicionales) La pantalla de bienvenida permite elegir entre multiples niveles (Nivel 1 y Nivel 2), cada uno con su propio mapa y limite de tiempo.
- (10 puntos) Pantalla de exito al cumplir la condicion del nivel.

## Controles

- W / S: avanzar y retroceder.
- A / D: rotar la camara.
- Y: alternar rotacion con el mouse (horizontal).
- Flechas Arriba/Abajo: navegar el menu de bienvenida.
- Enter: confirmar seleccion en el menu.
- Esc: salir o volver segun la pantalla.
- R: reiniciar y volver a la pantalla de bienvenida tras exito o game over.

## Texturas

Las texturas del mundo 3D fueron obtenidas de recursos libres disponibles en internet.
