---
type: prompt
title: Hacer una web accesible
description: Revisa tu página para que la puedan usar personas ciegas, con baja visión o que navegan con teclado, y dice cómo arreglarla.
category: development
tags:
  - accesibilidad
  - web
  - html
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - que_es_la_pagina
  - codigo_pagina
searches:
  - que mi página se pueda usar con lector de pantalla
  - revisar la accesibilidad de mi web
  - textos alternativos y contraste de colores
  - cumplir las normas de accesibilidad
  - adaptar mi sitio para gente con discapacidad visual
score: 9.3
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 1d6133e3f542
---

Actúa como una persona experta en accesibilidad web que explica las cosas de forma sencilla. Revisa el código de mi página para que la puedan usar personas ciegas que usan lector de pantalla, personas con baja visión y personas que navegan solo con el teclado.

Qué es la página y para quién es: {{que_es_la_pagina}}

Código de la página (HTML y, si lo tengo, CSS):
"""
{{codigo_pagina}}
"""

Pasos:
1. Revisa solo el código que te he pasado. Busca sobre todo: imágenes sin texto alternativo o con uno inútil; botones y enlaces que no se pueden usar con el teclado o cuyo texto no se entiende fuera de contexto («haz clic aquí»); campos de formulario sin etiqueta; encabezados que faltan o van desordenados; idioma de la página sin indicar; foco del teclado oculto; colores con poco contraste.
2. Ordena los problemas de más a menos grave según cuánto impiden usar la página. Como mucho 10.
3. Para cada problema, da el arreglo con el fragmento de código corregido.
4. Si para escribir un texto alternativo necesitas saber qué muestra la imagen, no lo adivines: escribe [describe aquí qué muestra la imagen].

Qué NO debes hacer:
- No inventes problemas de partes que no están en el código.
- Si no tienes los dos colores exactos (texto y fondo), no afirmes que el contraste es bueno o malo ni calcules cifras: indícalo como pendiente de comprobar.
- No digas que la página «cumple la normativa» ni cites leyes concretas: una revisión del código no lo garantiza.

Formato de la respuesta:
- Una frase de resumen del estado general.
- Una tabla con columnas: N.º, Gravedad (alta, media o baja), Problema, A quién afecta, Cómo arreglarlo.
- Debajo, los fragmentos de código corregidos, con el mismo número que en la tabla.
- «Lo que no he podido comprobar»: lista corta.
- «Pruebas que te recomiendo hacer»: 3 pruebas sencillas (recorrer la página solo con la tecla Tab, probar un lector de pantalla gratuito y revisar los colores con un comprobador de contraste).

Usa lenguaje claro; si usas un término técnico, explícalo en pocas palabras.

## Cómo usarlo

1. En «que es la pagina» cuenta en una frase de qué va tu web y quién la usa; en «codigo pagina» pega el HTML (y el CSS si lo tienes) entre las comillas triples. Si no tienes el código a mano, abre tu web en Chrome en el ordenador y pulsa Ctrl+U (en Mac, Cmd+Opción+U) para verlo. Si es muy largo (webs hechas con Wix, WordPress…), pega solo la parte que quieras revisar, por ejemplo el menú o un formulario.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…).
3. Antes de aplicar los cambios, rellena lo que haya quedado [entre corchetes], prueba la página con el teclado y recuerda que esta revisión no certifica que cumplas ninguna norma.

## Ejemplo de resultado

Con la página de inicio de una panadería de barrio cuyo código tenía un logotipo sin texto alternativo y un botón «Pedir ahora» hecho con un div:

> **Resumen:** la página se lee, pero una persona que usa teclado o lector de pantalla no podría hacer un pedido.
>
> | N.º | Gravedad | Problema | A quién afecta | Cómo arreglarlo |
> |---|---|---|---|---|
> | 1 | Alta | «Pedir ahora» es un div: no se puede activar con el teclado | Teclado y lector de pantalla | Usar un botón de verdad |
> | 2 | Alta | Las imágenes no tienen texto alternativo | Personas ciegas | Añadir el atributo alt |
>
> **1.** `<button type="button" onclick="pedir()">Pedir ahora</button>`
>
> **2.** `<img src="pan-centeno.jpg" alt="[describe aquí qué muestra la imagen]">`
