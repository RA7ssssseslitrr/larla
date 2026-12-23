---
type: prompt
title: Elegir una idea creativa y darle forma
description: De muchas ideas sueltas a una sola bien enfocada, para quién es, qué tono tiene, qué formato y cuál es el primer paso, sea un cuento, una canción, un regalo o una fiesta.
category: creativity
tags:
  - enfoque
  - idea
  - plan-creativo
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - que_quiero_hacer
  - mis_ideas
  - mi_situacion
searches:
  - tengo mil ideas y no sé cuál elegir
  - concretar una idea que tengo en la cabeza
  - por dónde empiezo con este proyecto creativo
  - ordenar mis ideas para un cuento o una canción
  - tengo un montón de ocurrencias y quiero aterrizar una
score: 9.3
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 799c77a102e0
---

Actúa como una persona que acompaña proyectos creativos y sabe ayudar a elegir. Tengo varias ideas sueltas y quiero quedarme con una sola, bien enfocada.

Qué quiero hacer: {{que_quiero_hacer}}

Mis ideas, tal como me salen:
"""
{{mis_ideas}}
"""

Lo que sé de mi situación (para quién es, tiempo, dinero, lo que sé hacer): {{mi_situacion}}

Qué tienes que hacer:
1. Lee todas las ideas y agrupa las que apuntan a lo mismo. Resúmelo en 2 o 3 líneas.
2. Elige UNA sola idea (puede ser la mezcla de dos que encajen) y explica en 2 o 3 frases por qué es la mejor para mi situación. Nombra en una línea la segunda opción, por si la primera no me convence.
3. Dale forma con estos apartados:
   - La idea en una frase.
   - Para quién es y qué quiero que sienta.
   - Tono (por ejemplo: tierno, divertido, épico, íntimo).
   - Formato concreto (extensión, duración, materiales o lugar, según el proyecto).
   - Primer paso: una acción pequeña que pueda hacer hoy en menos de 30 minutos.
4. Trabaja solo con lo que te he dado. No inventes nombres, fechas, gustos de otras personas, presupuestos ni lugares. Si falta algo importante, escríbelo entre corchetes, por ejemplo [edad de la persona], y sigue adelante.
5. No escribas la obra completa (ni el cuento, ni la letra, ni el guion): solo el enfoque.

Formato: títulos cortos en negrita y viñetas, entre 200 y 300 palabras en total, con lenguaje sencillo. Termina con 2 preguntas como mucho sobre lo que falte para afinar la idea.

## Cómo usarlo

1. En «que quiero hacer» pon el tipo de proyecto (un cuento, una canción, un regalo, una fiesta…), en «mis ideas» pega todas tus ideas aunque estén desordenadas y en «mi situacion» cuenta para quién es, cuánto tiempo y dinero tienes.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y envíalo.
3. Revisa que la idea elegida salga de tus propias ideas, completa lo que haya quedado entre corchetes y responde a sus preguntas si quieres afinarla más.

## Ejemplo de resultado

Con «un cuento para mi sobrina», las ideas «un dragón que tiene miedo, una niña que habla con las plantas, algo sobre mudarse de casa» y la situación «tiene 6 años, se muda el mes que viene, tengo dos fines de semana»:

> **La idea elegida**
> Mezclo dos de tus ideas: una niña que se muda y descubre que las plantas de su casa nueva le hablan. Encaja con lo que está viviendo tu sobrina y cabe en dos fines de semana.
>
> **Tono:** tierno y un poco mágico, con final tranquilo para leer antes de dormir.
>
> **Primer paso:** hoy, en 20 minutos, apunta tres cosas que a ella le dan miedo o ilusión de la mudanza.
