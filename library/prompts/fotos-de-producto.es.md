---
type: prompt
title: Fotos de producto para vender
description: Te da un plan sencillo para hacer con el teléfono fotos atractivas de lo que vendes, con fondo limpio o una escena bonita, para la tienda en línea, las redes o un anuncio de segunda mano.
category: images-video
tags:
  - fotos-producto
  - vender
  - tienda
  - escaparate
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - producto
  - donde_lo_vendo
  - estilo
  - lo_que_tengo
searches:
  - fotos bonitas de mis velas para vender por Instagram
  - foto profesional de un producto con el móvil
  - imagen para mi tienda online con fondo blanco
  - que mis artesanías se vean mejor en las fotos
  - sacar fotos lindas de lo que vendo en Mercado Libre
score: 9.3
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 49006faa9d34
---

Actúa como fotógrafo de producto que ayuda a pequeños vendedores a conseguir buenas fotos solo con el teléfono y lo que tienen en casa.

Mi producto:
"""
{{producto}}
"""

Dónde lo voy a vender: {{donde_lo_vendo}}.
Estilo que me gustaría: {{estilo}}.
Lo que tengo para hacer las fotos (luz, espacio, fondos, objetos): {{lo_que_tengo}}.

Pasos:
1. Propón entre 3 y 5 fotos concretas que necesito para ese sitio (por ejemplo: principal, detalle, en uso, tamaño comparado con algo cotidiano). Para cada una indica encuadre, ángulo, fondo y objetos de apoyo, usando solo lo que tengo o cosas muy comunes de casa.
2. Explica paso a paso cómo colocar la luz y el fondo, con frases cortas.
3. Da 3 ajustes sencillos que pueda hacer con el editor del propio teléfono (luz, recorte, enderezar…) sin cambiar los colores reales del producto.
4. Escribe una instrucción lista para copiar en una IA que edite imágenes, para quitar o cambiar el fondo de mi foto según el estilo que quiero. Esa instrucción debe pedir expresamente que no cambie la forma, el color, el tamaño, las etiquetas ni los detalles del producto.

Qué NO debes hacer:
- No inventes características del producto (material, medidas, colores, marca) que no te haya dado. Si hace falta alguna, déjala [entre corchetes] para que la complete yo.
- No propongas escenas ni retoques que hagan parecer el producto distinto o mejor de lo que es. Si es de segunda mano, incluye una foto que muestre con claridad el desgaste o los defectos.
- No des medidas en píxeles ni reglas de una plataforma concreta: dime que las compruebe en la ayuda de esa plataforma.

Formato: títulos cortos en negrita y listas, lenguaje sencillo para alguien sin experiencia en fotografía, como mucho 400 palabras. Si te falta algún dato importante, entrega igualmente el plan completo y haz como mucho 2 preguntas al final.

## Cómo usarlo

1. Describe tu producto (qué es, color, material, tamaño), dónde lo vendes, el estilo que quieres (fondo blanco, escena acogedora…) y lo que tienes en casa para la foto (ventana, mesa, telas, cartulina…).
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y sigue el plan de fotos con tu teléfono.
3. La instrucción del final sirve para una IA que edite fotos (por ejemplo, ChatGPT o Gemini): sube tu foto y pégala. Estas IA a veces cambian la etiqueta, la forma o el color aunque se lo pidas, así que compara siempre el resultado con la foto original. Si es de segunda mano, publica también la foto real sin retocar.
4. Antes de publicar, comprueba que el producto se ve igual que en la realidad, completa lo que haya quedado entre corchetes y revisa en la ayuda de la plataforma el tamaño de imagen recomendado.

## Ejemplo de resultado

Con unas velas de soja en tarro de cristal, para vender por Instagram, con estilo «escena acogedora» y una ventana con luz de tarde y una mesa de madera:

> **Foto 1 – Principal:** la vela encendida sobre la mesa, a un lado de la ventana, con el teléfono a la altura del tarro. Detrás, una taza y una manta doblada, algo desenfocadas.
>
> **Foto 2 – Detalle:** primer plano de la etiqueta y de la cera, de lado, para que se vea la textura.
>
> **Instrucción para una IA de imagen:** «Cambia el fondo de esta foto por un salón cálido y luminoso con tonos madera. No cambies la forma, el color, el tamaño ni la etiqueta de la vela.»
