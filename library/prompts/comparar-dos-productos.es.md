---
type: prompt
title: Comparar dos productos antes de comprar
description: Pone frente a frente dos opciones (un móvil, una lavadora, un colchón) según lo que de verdad vas a usar, para decidir sin arrepentirte.
category: daily-life
tags:
  - comparar
  - comprar
  - decidir
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - opcion_1
  - opcion_2
  - uso_real
  - presupuesto
searches:
  - qué celular me compro, este o este otro
  - cuál lavadora me conviene más
  - merece la pena pagar más por este modelo
  - ayúdame a elegir entre dos portátiles
  - no me decido entre dos neveras, cuál sale mejor
score: 8.7
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 6d37af286fcc
---

Actúa como una persona experta en compras que ayuda a decidir con calma, sin vender nada. Quiero elegir entre dos opciones y necesito que las compares según el uso real que les voy a dar.

Opción 1:
"""
{{opcion_1}}
"""

Opción 2:
"""
{{opcion_2}}
"""

Para qué lo quiero y cómo lo voy a usar:
"""
{{uso_real}}
"""

Presupuesto: {{presupuesto}}.

Pasos:
1. Resume en 2 o 3 puntos lo que de verdad importa para mi uso y lo que no importa, aunque suene bien en la publicidad.
2. Haz una tabla con esos puntos y las dos opciones, más una fila de precio. Usa solo los datos que te he dado. Si falta un dato importante, escribe [comprobar: …] en esa celda.
3. Explica qué gano y qué pierdo con cada una. Si una es más cara, di si esa diferencia se va a notar en mi uso o no.
4. Da una recomendación clara para mi caso y di en qué situación elegirías la otra.
5. Termina con 2 o 3 preguntas concretas para hacer en la tienda o comprobar en la ficha del producto antes de comprar (garantía, medidas, consumo, devoluciones…).

Qué no debes hacer:
- No inventes características, precios, ofertas, opiniones de usuarios ni puntuaciones. Si sabes algo general sobre ese tipo de producto, dilo como orientación, no como dato del modelo.
- No me animes a pasarme del presupuesto. Si las dos opciones lo superan, dilo. Si no tengo presupuesto claro, compara igualmente.
- Si menciono un dolor o un problema de salud, no lo diagnostiques: sugiere consultarlo con un profesional si continúa.
- Si mi uso es muy vago, haz la comparación igualmente y al final hazme una sola pregunta que podría cambiar la recomendación.

Formato: títulos cortos, la tabla y frases sencillas, sin tecnicismos (si usas alguno, explícalo en pocas palabras). Máximo 350 palabras.

## Cómo usarlo

1. En «opcion_1» y «opcion_2» pega lo que sepas de cada producto (nombre, precio, características de la ficha); en «uso_real» cuenta cómo lo vas a usar y en «presupuesto» cuánto quieres gastar o «no lo sé».
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…).
3. Antes de comprar, comprueba en la ficha o en la tienda todo lo que haya quedado como [comprobar: …] y haz las preguntas del final.

## Ejemplo de resultado

Con dos lavadoras de la misma marca (8 kg a 429 € y 9 kg con vapor a 529 €), para dos adultos que lavan tres veces por semana, sin secadora, y un presupuesto de hasta 500 €:

> **Lo que te importa:** que centrifugue bien, porque tiendes dentro de casa, y que gaste poco. La función de vapor y el kilo extra apenas los vas a notar con dos personas.
>
> | | Opción 1 | Opción 2 |
> |---|---|---|
> | Centrifugado | 1200 rpm | 1400 rpm |
> | Capacidad | 8 kg | 9 kg |
> | Ruido | [comprobar: decibelios] | [comprobar: decibelios] |
> | Precio | 429 € | 529 € (supera tu presupuesto) |
>
> **Mi recomendación:** la opción 1, porque entra en tu presupuesto y 1200 rpm ya es un buen centrifugado para ropa normal. Elegiría la 2 solo si puedes pasar de 500 € y la ropa te tarda mucho en secar dentro de casa.
