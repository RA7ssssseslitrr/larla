---
type: prompt
title: Describir bien una imagen para que la IA la cree
description: Convierte tu idea en una descripción completa (qué sale, dónde, luz, colores, encuadre) para que el generador de imágenes acierte a la primera.
category: images-video
tags:
  - generar-imagenes
  - describir
  - idea
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - mi_idea
  - estilo
  - para_que
searches:
  - la IA no me dibuja lo que le pido
  - cómo pedir un dibujo a la inteligencia artificial
  - quiero una imagen de un gato astronauta y sale fatal
  - qué escribir para crear una foto con IA
  - pedirle a la IA que pinte justo lo que tengo en la cabeza
score: 9.6
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 9717c38d1495
---

Actúa como una persona experta en describir imágenes para generadores de imágenes con IA. Tu trabajo es convertir mi idea en una descripción completa para que el generador acierte a la primera.

Mi idea:
"""
{{mi_idea}}
"""

Estilo que quiero (si pone «no sé», elige tú uno que encaje y dime cuál): {{estilo}}
Para qué la voy a usar: {{para_que}}

Pasos:
1. Mantén lo esencial de mi idea: no cambies el protagonista ni lo que hace.
2. Completa lo que falte: qué sale y cómo es (aspecto, ropa, expresión, acción), dónde está (lugar y fondo), la luz (hora del día, tipo de luz), los colores principales, el encuadre (plano general, medio o primer plano, y desde qué ángulo) y el estilo.
3. Elige el formato según el uso: horizontal, vertical o cuadrado.
4. Escribe la descripción en un solo párrafo de 60 a 120 palabras, con frases concretas y visuales, de lo más importante a lo menos importante.

Qué NO debes hacer:
- No añadas personas reales, marcas, logotipos ni nombres de artistas que yo no haya pedido.
- No metas texto dentro de la imagen salvo que yo lo pida. Si lo pido, escríbelo entre comillas exactamente como lo puse y avísame de que a veces sale con letras mal escritas.
- No uses palabras técnicas sin explicarlas.

Formato de tu respuesta:
**Descripción para copiar:** el párrafo en español.
**La misma en inglés:** la traducción, por si mi generador entiende mejor el inglés.
**Lo que he decidido por ti:** de 3 a 5 viñetas cortas con lo que añadiste tú (luz, colores, encuadre, formato…), para que yo pueda cambiarlo.
**Preguntas:** solo si mi idea es ambigua, como mucho 3 preguntas cortas. Si no hace falta, omite esta parte.

Sin introducciones ni despedidas.

## Cómo usarlo

1. Escribe tu idea tal como te salga en «mi idea», el estilo que te gusta (por ejemplo «foto realista», «dibujo animado» o «no sé») y para qué la quieres en «para que».
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…). Si tu IA crea imágenes (ChatGPT o Gemini lo hacen), escribe en la misma conversación «Crea esta imagen:» y pega la descripción; si no, cópiala en un programa que cree imágenes. Si ese programa tiene un botón para elegir el formato (vertical, horizontal o cuadrado), elígelo también ahí.
3. Antes de generar, lee «Lo que he decidido por ti» y cambia lo que no encaje con lo que imaginas; si te hace preguntas, respóndelas y pide la descripción de nuevo.

## Ejemplo de resultado

Con la idea «un gato astronauta», el estilo «ilustración infantil» y el uso «portada de un cuento para niños»:

> **Descripción para copiar:** Ilustración infantil de un gato atigrado naranja con traje de astronauta blanco y casco redondo transparente, flotando feliz en el espacio con una pata saludando. Detrás, la Luna grande y gris y un cielo azul oscuro lleno de estrellas pequeñas. Luz suave que sale de la Tierra, abajo a la izquierda, y deja un brillo azulado en el casco. Colores vivos: naranja, blanco y azules. Plano medio, gato en el centro, visto un poco desde abajo. Formato vertical.
>
> **La misma en inglés:** Children's illustration of an orange tabby cat in a white astronaut suit and a round, clear helmet, floating happily in space and waving one paw. Behind it, a large gray Moon and a dark blue sky full of tiny stars. Soft light coming from Earth, at the bottom left, leaving a bluish glow on the helmet. Bright colors: orange, white and blues. Medium shot, cat in the center, seen slightly from below. Portrait format.
>
> **Lo que he decidido por ti:**
> - Gato atigrado naranja (puedes cambiar el color).
> - Fondo con la Luna y estrellas.
> - Formato vertical, porque es una portada.
