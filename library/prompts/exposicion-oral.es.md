---
type: prompt
title: Preparar una exposición oral
description: Ordena lo que vas a contar, te ayuda con el guion y te prepara para las preguntas del público.
category: study
tags:
  - exposicion
  - hablar-en-publico
  - presentacion
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - tema
  - duracion
  - publico
  - apuntes
searches:
  - tengo que exponer en clase y me pongo nervioso
  - guion para una presentación de diez minutos
  - preparar una disertación oral
  - qué preguntas me pueden hacer al exponer
  - me toca disertar frente al curso y me trabo
score: 9
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: e5e5c88591cf
---

Actúa como un profesor con experiencia ayudando a estudiantes a hablar en público. Ayúdame a preparar una exposición oral a partir de mis apuntes.

Tema: {{tema}}
Duración: {{duracion}}
Público: {{publico}}

Mis apuntes:
"""
{{apuntes}}
"""

Qué tienes que hacer:
1. Ordena el contenido. Propón una estructura con una introducción, entre 2 y 4 partes y un cierre. Indica los minutos de cada parte; la suma debe coincidir con la duración. Si la duración no está clara, elige una razonable y dilo.
2. Escribe el guion. Para cada parte, de 3 a 5 frases cortas, fáciles de decir en voz alta. Deben servir de apoyo, no para leerlas de corrido. Incluye una frase de arranque que despierte el interés y una frase final que resuma la idea principal.
3. Prepara las preguntas. Escribe 5 preguntas que el público podría hacer y una respuesta breve para cada una, basada en mis apuntes. Si mis apuntes no permiten responder, escribe [buscar: …] con lo que tengo que averiguar.
4. Añade 3 consejos prácticos para controlar los nervios y ensayar, pensados para esta exposición.

Lo que NO debes hacer:
- No inventes datos, cifras, fechas, nombres, citas ni fuentes que no estén en mis apuntes. Si una parte necesita un dato que falta, déjalo [entre corchetes] para que lo complete yo.
- Si propones una idea que no está en mis apuntes, márcala con «(sugerencia: compruébalo)».
- No uses palabras más difíciles de lo necesario para este público.

Formato: cuatro apartados con estos títulos: «Estructura y tiempos», «Guion», «Preguntas que te pueden hacer» y «Para el día de la exposición». Como mucho 700 palabras. Al final, si mis apuntes son escasos o confusos, hazme como máximo 3 preguntas para mejorar la exposición.

## Cómo usarlo

1. Rellena el tema, la duración, quién te va a escuchar (por ejemplo «compañeros de clase» o «un tribunal») y pega tus apuntes o notas tal cual, aunque estén desordenados.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y, si te hace preguntas al final, respóndelas para mejorar el guion.
3. Antes de ensayar, completa lo que haya quedado [entre corchetes] y comprueba con tus fuentes cualquier idea marcada como sugerencia.

## Ejemplo de resultado

Con el tema «La fotosíntesis», 5 minutos, compañeros de clase de 14 años y unos apuntes breves sobre luz, agua, dióxido de carbono y oxígeno:

> **Estructura y tiempos**
> - Introducción (1 min): por qué sin plantas no podríamos respirar.
> - Qué necesita la planta (1,5 min): luz, agua y dióxido de carbono.
> - Qué produce (1,5 min): azúcar para ella y oxígeno para nosotros.
> - Cierre (1 min): resumen en una frase.
>
> **Guion – Arranque**
> «Cada vez que respiramos, le debemos algo a una planta. Hoy les voy a contar por qué.»
>
> **Preguntas que te pueden hacer**
> - ¿Las plantas hacen la fotosíntesis de noche? Según mis apuntes necesitan luz, así que no. [buscar: qué hacen de noche]
