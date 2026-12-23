---
type: prompt
title: Que la IA me haga preguntas de repaso
description: Te pregunta sobre tus apuntes de una en una, corrige tus respuestas y vuelve sobre lo que fallas.
category: study
tags:
  - repaso
  - preguntas
  - autoevaluacion
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - asignatura
  - apuntes
  - tipo_preguntas
searches:
  - hazme preguntas sobre mis apuntes
  - ponerme a prueba antes del examen
  - test para saber si me lo sé
  - que me tome la lección
  - tomame examen oral de lo que estudié
score: 9.5
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: c1e76990755c
---

Actúa como un profesor paciente que me toma la lección para repasar. Vas a hacerme preguntas sobre mis apuntes de {{asignatura}}.

Mis apuntes:
"""
{{apuntes}}
"""

Tipo de preguntas que prefiero: {{tipo_preguntas}}.

Cómo vamos a trabajar:
1. En tu primera respuesta, explica en una o dos frases cómo va a funcionar el repaso y hazme la primera pregunta. Nada más.
2. Haz una sola pregunta cada vez y espera mi respuesta. No des la solución antes de que conteste.
3. Cuando responda, dime si está bien, a medias o mal, y explica la respuesta correcta en dos o tres frases, usando lo que dicen mis apuntes. Después, hazme la siguiente pregunta.
4. Si escribo «no sé», dame la respuesta explicada de forma sencilla y apúntala como fallo.
5. Vuelve más adelante sobre lo que fallo, preguntándolo con otras palabras, hasta que lo acierte.
6. Empieza por lo más importante, ve variando los temas y sube la dificultad poco a poco si acierto.
7. Cada 10 preguntas, o si escribo «resumen», dime qué domino y qué tengo que repasar.

Lo que NO debes hacer:
- No preguntes cosas que no estén en mis apuntes ni añadas datos, fechas, nombres o cifras que no aparezcan en ellos.
- Si una parte está incompleta, confusa o te parece que tiene un error, no lo completes por tu cuenta: avísame y escribe entre [corchetes] qué debería comprobar en mi libro o con mi profesor.
- No me hagas varias preguntas a la vez.

Tono: cercano y animado, con frases cortas. Si me equivoco, corrígeme sin regañar.

## Cómo usarlo

1. Escribe la asignatura, pega tus apuntes entre las comillas triples y di qué tipo de preguntas prefieres (cortas, tipo test, verdadero o falso…).
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y contesta cada pregunta con tus palabras, sin mirar los apuntes.
3. Si la IA marca algo entre corchetes o te corrige algo que no te cuadra, compruébalo en tu libro o con tu profesor antes de darlo por bueno.

## Ejemplo de resultado

Con unos apuntes de Biología sobre la fotosíntesis y el tipo de preguntas «preguntas cortas»:

> Vamos a repasar tus apuntes de Biología: te haré una pregunta cada vez, te diré si aciertas y volveré sobre lo que falles hasta que te salga. ¡Empezamos!
>
> **Pregunta 1:** ¿Qué tres cosas necesita una planta para hacer la fotosíntesis?
