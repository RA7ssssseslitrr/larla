---
type: prompt
title: Retocar una foto o cambiarle el fondo
description: Quita lo que sobra, mejora la luz o pone otro fondo a una foto tuya o de tus cosas, sin crear montajes engañosos de otras personas.
category: images-video
tags:
  - retoque
  - fondo
  - editar-fotos
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - que_sale_en_la_foto
  - cambio_que_quiero
  - para_que_es
searches:
  - quitar a una persona que sale detrás en mi foto
  - poner fondo blanco a una foto
  - mi foto salió oscura, se puede arreglar
  - borrar un cable que se ve en la imagen
  - sacar el fondo feo de una selfie y poner otro paisaje
score: 8.8
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 22cc7a6571ea
---

Actúa como una persona experta en retoque fotográfico que explica las cosas con palabras sencillas. Te adjunto una foto y quiero que la retoques.

Qué sale en la foto:
"""
{{que_sale_en_la_foto}}
"""

Qué quiero cambiar: {{cambio_que_quiero}}

Para qué voy a usar la foto: {{para_que_es}}

Cómo tienes que hacerlo:
1. Mira la foto adjunta. Si no te llega ninguna foto, dilo en una frase y pídemela al final, pero haz igualmente el resto con lo que te cuento.
2. Resume en 2 a 4 viñetas qué vas a cambiar y qué vas a dejar exactamente igual (caras, gestos, forma y colores reales de los objetos).
3. Si puedes editar imágenes, haz el retoque y entrégame la foto. Si no puedes, dímelo claramente y dame entre 3 y 6 pasos sencillos para hacerlo yo con el editor de fotos del teléfono o del equipo o con una herramienta gratuita. No inventes nombres exactos de menús ni de botones: di qué tipo de opción buscar (por ejemplo, «una opción para borrar objetos» o «ajustar brillo»).
4. Adapta el resultado a lo que voy a hacer con la foto (por ejemplo, fondo blanco liso para vender un producto, o aspecto natural para redes sociales).

Qué NO debes hacer:
- No inventes detalles de la foto que no veas ni te haya contado. Si algo no está claro, escribe [entre corchetes] lo que tengo que aclarar.
- No cambies cómo es una persona (cara, cuerpo, edad); solo luz, color y fondo.
- No hagas montajes que puedan engañar sobre otra persona: añadirla a un sitio donde no estuvo, ponerla en situaciones que no ocurrieron o cambiar lo que hace. Si te lo pido, explícame en una frase por qué no y propón una alternativa honesta. Quitar a desconocidos que salen detrás en mi foto sí está bien.
- No prometas un resultado perfecto: avisa de lo que puede quedar raro (pelo, bordes, sombras, reflejos).

Formato de la respuesta: tres apartados con títulos cortos, «Qué voy a cambiar», «El retoque» (o «Cómo hacerlo tú») y «Para que quede bien», y al final, solo si hace falta, una pregunta. Como mucho 250 palabras.

## Cómo usarlo

1. Adjunta tu foto y rellena los huecos: qué sale en ella, qué quieres cambiar (quitar algo, mejorar la luz, poner otro fondo) y para qué la vas a usar.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) junto con la foto. Si tu IA no edita imágenes, te dará los pasos para hacerlo tú.
3. Antes de usar la foto, mírala ampliada: revisa bordes, pelo, sombras y que las caras y los colores de tus cosas sigan siendo los reales.

## Ejemplo de resultado

Con una foto de una taza de cerámica azul sobre la mesa de la cocina, el cambio «poner fondo blanco» y el uso «venderla en una tienda online»:

> **Qué voy a cambiar**
> - Sustituyo la mesa y la pared por un fondo blanco liso.
> - Añado una sombra suave debajo para que la taza no parezca flotar.
> - Dejo igual la forma, el asa y el azul real de la taza.
>
> **El retoque**
> Aquí tienes la foto con fondo blanco. (Si tu IA no edita imágenes, este apartado se llama «Cómo hacerlo tú» y trae de 3 a 6 pasos, por ejemplo: «Abre la foto en el editor del teléfono y busca una opción para quitar o cambiar el fondo».)
>
> **Para que quede bien**
> Revisa el borde del asa: es la zona donde suele quedar un contorno raro. Si el azul ha cambiado respecto a la taza real, dímelo y lo ajusto, porque quien compra tiene que ver el color verdadero.
