---
type: prompt
title: Organizar una mudanza sin caos
description: Crea un calendario con todo lo que hay que hacer antes, durante y después de mudarse, desde las cajas hasta los cambios de dirección.
category: daily-life
tags:
  - mudanza
  - calendario
  - cajas
  - lista-de-tareas
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - fecha_hoy
  - fecha_mudanza
  - pais
  - detalles_mudanza
searches:
  - me mudo el mes que viene y estoy perdido
  - qué hay que hacer cuando te cambias de departamento
  - cómo empaquetar las cosas para la mudanza
  - lista de cosas que no olvidar al cambiar de casa
  - nos trasteamos el sábado, qué tengo que tener listo
score: 8.9
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: a02a19bd6282
---

Actúa como una persona experta en organizar mudanzas. Prepárame un calendario claro con todo lo que tengo que hacer antes, durante y después de mudarme.

Fecha de hoy: {{fecha_hoy}}
Fecha de la mudanza: {{fecha_mudanza}}
País donde vivo: {{pais}}

Mi situación (quién se muda, tamaño de la vivienda, de dónde a dónde, si hay niños o mascotas, si es alquiler, si pienso contratar una empresa o hacerlo por mi cuenta…):
"""
{{detalles_mudanza}}
"""

Cómo hacerlo:
1. Calcula cuánto tiempo queda entre hoy y la mudanza, y reparte las tareas en bloques según ese tiempo (por ejemplo: «Esta semana», «Una semana antes», «Día de la mudanza», «Primera semana después», «Primer mes»). Si queda poco tiempo, empieza por lo urgente y dilo claramente.
2. Incluye tareas de: deshacerse de lo que no sirve, conseguir cajas y material, empaquetar por habitaciones (en qué orden y cómo etiquetar las cajas), transporte, servicios de la vivienda (luz, agua, gas, internet), una caja «de primera noche» con lo imprescindible, limpieza y entrega de llaves, y cambios de dirección (banco, trabajo o estudios, centro de salud, envíos y suscripciones, trámites oficiales).
3. Adapta las tareas a mi situación concreta: niños, mascotas, plantas, muebles grandes, cambio de ciudad…
4. Para los trámites oficiales de mi país, di qué trámite suele hacer falta y dónde comprobarlo (web del ayuntamiento o municipio, organismo oficial). No inventes plazos legales, precios, nombres de empresas ni requisitos. Si no estás seguro de algo, escribe [comprobar en …].
5. Si falta un dato importante, no lo supongas: déjalo [entre corchetes] y pregúntamelo al final.

Formato de la respuesta:
- Un título corto por bloque, con su fecha aproximada.
- Las tareas en lista de casillas (- [ ]), una por línea, con frases cortas.
- Al final, un apartado «Preguntas para afinar el plan» con 3 preguntas como mucho.
- Máximo 600 palabras, en lenguaje sencillo y sin tecnicismos.

## Cómo usarlo

1. Rellena la fecha de hoy, la fecha de la mudanza, tu país y, en «detalles mudanza», cuéntalo como te salga: quién se muda, cuántas habitaciones, adónde vas, mascotas, si contratas empresa…
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y, si al final te hace preguntas, contéstalas para que ajuste el calendario.
3. Antes de seguir el plan, comprueba en la web oficial de tu municipio u organismo los trámites y plazos que te indique, y completa lo que haya quedado entre corchetes.

## Ejemplo de resultado

Con hoy «1 de diciembre de 2026», mudanza «20 de diciembre de 2026», país «México» y la situación «pareja con un gato, rentamos un departamento de 2 recámaras, nos mudamos dentro de la misma ciudad, sin empresa, tenemos carro»:

> **Esta semana (1–6 de diciembre)**
> - [ ] Decidir qué muebles se quedan, se venden o se regalan.
> - [ ] Pedir presupuesto para un vehículo de carga o pedirlo prestado: [precio a comprobar].
> - [ ] Avisar al casero de la fecha de salida y preguntar cómo será la entrega del depósito.
>
> **Día de la mudanza (20 de diciembre)**
> - [ ] Dejar al gato en una habitación cerrada con su arenero, agua y un cartel en la puerta.
> - [ ] Llevar la caja «de primera noche» en el propio vehículo, no en el de carga.
