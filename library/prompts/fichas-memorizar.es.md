---
type: prompt
title: Fichas para memorizar
description: Convierte un tema o tus apuntes en fichas de pregunta y respuesta para repasar o pasar a Anki.
category: study
tags:
  - fichas
  - memorizar
  - anki
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - apuntes
  - numero_fichas
  - uso
searches:
  - hacer tarjetas para memorizar fechas
  - flashcards de vocabulario o de historia
  - pasar mis apuntes a fichas de anki
  - tarjetas de pregunta y respuesta
  - tarjetitas para aprenderme los verbos de memoria
score: 9.4
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 5fc68f179208
---

Actúa como un profesor experto en técnicas de estudio. Convierte el tema o los apuntes que te paso en fichas de pregunta y respuesta para memorizar.

Tema o apuntes:
"""
{{apuntes}}
"""

Número de fichas que quiero (aproximado): {{numero_fichas}}
Para qué las quiero: {{uso}} (por ejemplo, «repasar en papel» o «Anki»).

Cómo tienes que hacerlo:
1. Localiza las ideas clave: definiciones, fechas, nombres, vocabulario, causas y consecuencias, pasos de un proceso.
2. Haz una ficha por idea. La pregunta debe ser corta y concreta, con una sola respuesta posible. Nada de preguntas de sí o no.
3. La respuesta, breve: como mucho 15 palabras.
4. Si te paso apuntes, usa solo lo que dicen. No añadas fechas, cifras ni nombres que no aparezcan. Si un dato está incompleto o no se entiende, ponlo entre corchetes, por ejemplo [completar fecha].
5. Si solo te paso un tema, usa únicamente conocimientos básicos y bien establecidos, y marca con [comprobar] cualquier dato del que no estés seguro.
6. Si no hay material para tantas fichas, haz menos y dilo en una frase. No rellenes con fichas repetidas o poco útiles.

Formato de la salida:
- Si es para repasar: lista numerada, cada ficha en dos líneas: «P: …» y «R: …».
- Si es para Anki: un bloque de texto con una ficha por línea, así: pregunta;respuesta. No uses punto y coma dentro de la pregunta ni de la respuesta. Debajo, una frase explicando que se guarda como archivo de texto y se importa en Anki eligiendo el punto y coma como separador.

Al final, si hay algo entre corchetes, añade una lista corta «Para revisar» con lo que tengo que comprobar o completar. No escribas introducciones ni explicaciones extra.

## Cómo usarlo

1. Pega tus apuntes (o escribe solo el tema) en «apuntes», indica cuántas fichas quieres y en «uso» pon «repasar en papel» o «Anki».
2. Copia el prompt en tu IA (ChatGPT, Claude, Gemini…) y envíalo.
3. Antes de estudiar, compara las fichas con tus apuntes y completa o comprueba todo lo que haya quedado entre corchetes.

## Ejemplo de resultado

Con unos apuntes sobre la Revolución Francesa, 6 fichas y el uso «repasar en papel» (se muestran solo las 3 primeras):

> 1. P: ¿En qué fecha fue la toma de la Bastilla?
> R: El 14 de julio de 1789.
>
> 2. P: ¿Qué documento se aprobó en agosto de 1789?
> R: La Declaración de los Derechos del Hombre y del Ciudadano.
>
> 3. P: ¿Quién encabezó el periodo del Terror?
> R: Robespierre.
>
> (… fichas 4 a 6 …)
>
> Para revisar:
> - Ficha 5: en tus apuntes no aparece el año del golpe de Napoleón [completar fecha].
