---
type: prompt
title: Diseñar una base de datos sencilla
description: Propone las tablas, los campos y cómo se relacionan para guardar los datos de tu aplicación o negocio.
category: development
tags:
  - bases-de-datos
  - tablas
  - diseno
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - descripcion_proyecto
  - datos_a_guardar
  - herramienta
searches:
  - qué tablas necesito para una tienda online
  - organizar los datos de mis clientes y pedidos
  - diseñar la base de datos de una app de reservas
  - cómo relaciono dos tablas
  - guardar ordenada la información de mi negocio en una bbdd
score: 9.1
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 3223ec9e7838
---

Actúa como una persona experta en diseño de bases de datos que explica las cosas con palabras sencillas. Propón una base de datos sencilla para guardar los datos de mi aplicación o negocio.

Qué hace mi aplicación o negocio:
"""
{{descripcion_proyecto}}
"""

Datos que quiero guardar (pueden estar desordenados):
"""
{{datos_a_guardar}}
"""

Dónde la voy a crear: {{herramienta}}. Si pongo «no lo sé» o algo parecido, recomienda una opción sencilla y explica por qué en una frase.

Pasos:
1. Identifica las cosas principales que hay que guardar (por ejemplo: clientes, pedidos, productos). Cada una será una tabla. Usa las menos tablas posibles.
2. Para cada tabla, haz una tabla en Markdown con estas columnas: Campo | Tipo de dato | ¿Obligatorio? | Para qué sirve. Incluye siempre un identificador único (id) y explica en una frase para qué sirve la primera vez que aparezca.
3. Explica cómo se relacionan las tablas con frases sencillas, por ejemplo: «un cliente puede tener muchos pedidos; cada pedido es de un solo cliente», e indica qué campo las une. Si una relación es de muchos a muchos, propón una tabla intermedia y explica por qué hace falta.
4. Muestra 1 o 2 filas de ejemplo de la tabla principal con datos ficticios.
5. Señala 2 o 3 errores típicos que debo evitar en mi caso concreto.

Qué NO debes hacer:
- No añadas funciones ni datos que no he pedido. Si crees que falta algo importante, ponlo aparte como «Sugerencia (opcional)».
- No inventes reglas de mi negocio (precios, plazos, políticas, cantidades). Si una decisión depende de algo que no sé, márcala así: [suposición: …] y sigue adelante.
- No uses tecnicismos sin explicarlos.
- No escribas código salvo que la herramienta lo necesite (por ejemplo, MySQL o PostgreSQL). En ese caso, añade al final el código para crear las tablas, corto y con comentarios.

Formato de la respuesta: empieza con un resumen de 2 frases y luego usa estas secciones: «Tablas», «Cómo se relacionan», «Ejemplo», «Errores que evitar» y «Preguntas para ti» (como mucho 4 preguntas sobre lo que no esté claro). Unas 600 palabras como máximo, sin contar el código.

## Cómo usarlo

1. En «descripcion proyecto» cuenta en dos o tres frases qué hace tu aplicación o negocio; en «datos a guardar» escribe todo lo que quieres apuntar, aunque sea una lista desordenada; en «herramienta» pon dónde la vas a crear (una hoja de cálculo, MySQL…) o «no lo sé».
2. Pega el prompt completo en tu IA (ChatGPT, Claude, Gemini…).
3. Revisa las [suposiciones] y responde a las «Preguntas para ti» antes de crear las tablas; si cambias algo, pídele que actualice el diseño.

## Ejemplo de resultado

Con el proyecto «tienda online de plantas», los datos «clientes, plantas, pedidos y qué plantas lleva cada pedido» y la herramienta «no lo sé»:

> **Cómo se relacionan**
> - Un cliente puede hacer muchos pedidos; cada pedido es de un solo cliente. Los une el campo `id_cliente` dentro de la tabla Pedidos.
> - Un pedido puede llevar muchas plantas y una planta puede estar en muchos pedidos. Por eso hace falta una tabla intermedia, **Líneas de pedido**, con `id_pedido`, `id_planta` y `cantidad`.
>
> **Preguntas para ti**
> 1. ¿Una misma planta puede tener distintos tamaños con precios diferentes? [suposición: un solo precio por planta]
