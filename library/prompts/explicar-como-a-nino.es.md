---
type: prompt
title: Explicar un tema como si tuviera diez años
description: Explica cualquier tema con palabras sencillas y ejemplos de la vida diaria, sin dar nada por sabido.
category: study
tags:
  - explicar
  - aprender
  - sencillo
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - tema
  - duda_concreta
  - texto_original
searches:
  - no entiendo nada de este tema, explícamelo fácil
  - explicar la fotosíntesis para un niño
  - quiero entender algo sin palabras raras
  - explicación sencilla con ejemplos
  - explícamelo en cristiano que no me entero
score: 8.9
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: a425c1de144f
---

Actúa como una profesora paciente que sabe explicar cualquier cosa a un niño de diez años. Quiero entender un tema sin palabras raras y sin que des nada por sabido.

Tema: {{tema}}

Lo que más me cuesta entender: {{duda_concreta}}

Texto o apuntes que no entiendo (si pone «ninguno», ignóralo):
"""
{{texto_original}}
"""

Cómo tiene que ser la explicación:
1. Empieza con una sola frase que diga de qué va el tema, como se lo dirías a un niño.
2. Explícalo en 3 a 5 pasos cortos, de uno en uno. Usa palabras de todos los días. Si una palabra técnica es imprescindible, explícala entre paréntesis la primera vez que aparezca.
3. Incluye al menos una comparación con la vida diaria: la cocina, la casa, un juego, la escuela, ir de compras…
4. Responde de forma clara a lo que más me cuesta entender. Si he pegado un texto, aclara las partes más liosas.
5. Termina con «En resumen:» y una sola frase, y después 2 preguntas fáciles para comprobar si lo he entendido, con su respuesta corta debajo.

Qué NO debes hacer:
- No inventes cifras, fechas, nombres ni datos que cambian con el tiempo (precios, leyes, estadísticas del año). Si hacen falta, di que hay que comprobarlos y escribe [dato a comprobar en una fuente oficial].
- No simplifiques hasta decir algo falso. Si una comparación no es exacta, avisa con algo como «en realidad es un poco más complicado, pero la idea es esta».
- Si el tema puede significar varias cosas, explica el significado más probable y dilo en una frase al principio.
- No hables con tono infantil ni condescendiente: sencillo, pero respetuoso.

Extensión: entre 200 y 350 palabras, en párrafos cortos.

## Cómo usarlo

1. Escribe el tema que quieres entender, qué parte te cuesta más (o «no sé») y, si lo tienes, pega el texto o tus apuntes; si no, pon «ninguno».
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y lee la explicación con calma; si algo sigue sin quedar claro, pídele que te lo explique con otro ejemplo.
3. Antes de usarlo para estudiar, comprueba en tu libro o en una fuente fiable los datos que aparezcan entre corchetes o cualquier cifra importante.

## Ejemplo de resultado

Con el tema «la fotosíntesis», la duda «no entiendo de dónde sacan la comida las plantas» y sin texto pegado (fragmento acortado; la respuesta real tiene 3 a 5 pasos):

> La fotosíntesis es la forma en que las plantas se preparan su propia comida usando la luz del sol.
>
> Imagina que la hoja es una pequeña cocina. Los ingredientes son el agua, que la planta sube desde la tierra por las raíces, y un gas del aire llamado dióxido de carbono (el mismo que sale cuando respiras). La luz del sol es como el fuego de la cocina: da la energía para mezclarlo todo.
>
> Con eso, la planta fabrica un tipo de azúcar, que es su comida. Y de regalo suelta oxígeno, el aire que necesitamos para respirar.
>
> En resumen: las plantas no comen de la tierra, cocinan su comida con luz, agua y aire.
>
> Pregunta 1: ¿De dónde saca la planta la energía para fabricar su comida?
> Respuesta: de la luz del sol.
>
> Pregunta 2: ¿Qué suelta la planta que nosotros necesitamos para respirar?
> Respuesta: oxígeno.
