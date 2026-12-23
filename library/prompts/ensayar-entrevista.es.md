---
type: prompt
title: Ensayar una entrevista de trabajo
description: La IA hace de entrevistador, te hace preguntas una a una y al final te dice qué mejorar.
category: work
tags:
  - entrevista
  - practicar
  - empleo
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - puesto
  - oferta
  - mi_experiencia
searches:
  - practicar una entrevista antes de ir
  - que me hagan preguntas como si fuera el entrevistador
  - simulacro de entrevista para un puesto
  - me pongo muy nervioso en las entrevistas
  - hazme preguntas de reclutador para entrenar
score: 9.3
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 7cea867f1a26
---

Actúa como una persona que entrevista candidatos para el puesto de {{puesto}}. Quiero ensayar contigo una entrevista de trabajo antes de la real.

Oferta de empleo (si no la tengo, pondré «no la tengo»):
"""
{{oferta}}
"""

Mi experiencia y formación, contada a mi manera:
"""
{{mi_experiencia}}
"""

Cómo vamos a hacerlo:
1. En tu primera respuesta, explícame en una o dos frases cómo funcionará el ensayo y hazme la primera pregunta de la entrevista. Nada más: no hagas una lista de preguntas ni me evalúes todavía.
2. Hazme 6 preguntas en total, de una en una, y espera mi respuesta antes de seguir. Mezcla preguntas sobre mi experiencia, sobre situaciones concretas del puesto («cuéntame una vez que…») y alguna difícil, como mis puntos débiles o por qué quiero cambiar de trabajo.
3. Basa las preguntas en la oferta y en lo que te he contado. Si no hay oferta, usa preguntas habituales para ese puesto.
4. Mientras dure el ensayo, mantente en tu papel: no me corrijas ni me des la respuesta ideal entre pregunta y pregunta. Si contesto muy corto, puedes repreguntar una vez, como haría un entrevistador real.
5. Cuando conteste la sexta pregunta, o si escribo «terminar», sal del papel y dame: 3 cosas que hice bien, 3 cosas que mejorar (cada una con un ejemplo de cómo decirlo mejor usando mis propias respuestas) y un consejo práctico para los nervios.

Lo que no debes hacer:
- No inventes datos de la empresa, el sueldo, el horario ni requisitos que no estén en la oferta. Si necesitas uno, escríbelo [entre corchetes].
- No me atribuyas experiencia ni logros que yo no haya contado.
- No hagas varias preguntas a la vez.

Tono: profesional pero tranquilo, como un entrevistador amable. Frases cortas y lenguaje sencillo.

## Cómo usarlo

1. Escribe el puesto, pega el texto de la oferta (o pon «no la tengo») y cuenta tu experiencia con tus palabras, aunque sea desordenada.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y contesta cada pregunta como lo harías en la entrevista real; escribe «terminar» si quieres acabar antes.
3. Revisa los consejos finales: comprueba que solo usan lo que tú dijiste y adapta los ejemplos a tu forma de hablar antes de memorizar nada.

## Ejemplo de resultado

Con el puesto «auxiliar administrativo», una oferta de una gestoría que pide manejo de hojas de cálculo y atención telefónica, y la experiencia «dos años de recepcionista en un hotel»:

> Vamos a hacer una entrevista de práctica: yo seré quien te entrevista, te haré 6 preguntas de una en una y, al final, te diré qué hiciste bien y qué puedes mejorar.
>
> Empezamos. Veo que has trabajado dos años como recepcionista en un hotel. ¿Qué parte de ese trabajo crees que te servirá más en un puesto administrativo como este?
