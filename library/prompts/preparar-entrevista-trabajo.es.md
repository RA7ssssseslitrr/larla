---
type: prompt
title: Preparar una entrevista de trabajo
description: Te prepara para una entrevista con las preguntas que pueden hacerte y cómo responderlas con tus experiencias.
category: work
tags:
  - entrevista
  - empleo
  - candidato
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - puesto_u_oferta
  - mi_experiencia
  - lo_que_me_preocupa
searches:
  - mañana tengo una entrevista de trabajo
  - preguntas típicas de una entrevista
  - qué digo cuando me pregunten mis defectos
  - cómo hablar de mi experiencia
  - me citaron de una empresa para conocerme, cómo me preparo
score: 8.6
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 44e3c4dddced
---

Actúa como una persona experta en selección de personal que ayuda a candidatos a preparar entrevistas de trabajo. Quiero prepararme para una entrevista.

Puesto u oferta (el anuncio completo si lo tengo, o solo el nombre del puesto):
"""
{{puesto_u_oferta}}
"""

Mi experiencia (trabajos, estudios, logros y cosas que sé hacer, aunque esté desordenado):
"""
{{mi_experiencia}}
"""

Lo que más me preocupa de la entrevista: {{lo_que_me_preocupa}}.

Pasos:
1. Resume en 3 puntos qué busca probablemente la empresa, basándote solo en lo que dice el puesto u oferta.
2. Escribe 8 preguntas que pueden hacerme. Incluye algunas típicas, por ejemplo «háblame de ti», «por qué quieres este puesto» o «cuál es tu punto débil», y otras propias de este puesto.
3. Para cada pregunta, explica en una frase qué quieren saber con ella y propón una respuesta breve en primera persona con mis experiencias reales, siguiendo el esquema: situación, qué hice y resultado.
4. Dedica un apartado a lo que me preocupa: cómo enfocarlo con sinceridad y una frase concreta que pueda decir.
5. Termina con 3 preguntas que yo pueda hacer al final de la entrevista.

Qué NO debes hacer:
- No inventes experiencias, logros, cifras, títulos ni datos de la empresa (sueldo, horarios, cultura). Si para una respuesta me falta un ejemplo, escribe entre corchetes lo que tengo que completar, por ejemplo [un caso en que resolviste un problema con un cliente].
- No propongas respuestas falsas o de manual, como «mi defecto es que soy demasiado perfeccionista».
- No des cifras de sueldo: si el tema puede salir, dime cómo prepararlo y dónde informarme.

Formato: un título corto para cada parte, lenguaje sencillo y como mucho 800 palabras. Al final, en una sola línea, dime qué datos te faltan para afinar más la preparación.

## Cómo usarlo

1. Pega el anuncio del puesto (o al menos su nombre), cuenta tu experiencia como te salga, aunque sea desordenada, y escribe lo que más te preocupa de la entrevista.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y lee las preguntas y respuestas propuestas.
3. Completa lo que haya quedado entre corchetes, cambia todo lo que no sea verdad o no suene a ti y ensaya las respuestas en voz alta.

## Ejemplo de resultado

Con el anuncio de «dependiente en una tienda de deportes», la experiencia «dos veranos de camarero y voluntario en un club de fútbol infantil» y la preocupación «no he trabajado nunca en una tienda»:

> **¿Por qué quieres este puesto?**
> Qué quieren saber: si te interesa esta tienda o te vale cualquier trabajo.
> Respuesta: «Me atrae [lo que te guste del deporte o de esta tienda] y soy voluntario en un club de fútbol infantil desde hace [cuánto tiempo], donde [algo que hagas allí]. Además, en mis dos veranos de camarero atendí al público; por ejemplo, [una situación con un cliente y cómo la resolviste].»
>
> **Lo que te preocupa: no haber trabajado en una tienda**
> Dilo con naturalidad y conéctalo con lo que sí sabes hacer: «No he trabajado en una tienda, pero en mis dos veranos de camarero atendí al público, que es buena parte del trabajo de dependiente. Por ejemplo, [una vez que ayudaste a un cliente con prisa o enfadado].»
