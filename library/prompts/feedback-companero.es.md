---
type: prompt
title: Dar feedback a un compañero
description: Te ayuda a decirle a un compañero o a alguien de tu equipo lo que puede mejorar, con respeto y de forma útil.
category: work
tags:
  - feedback
  - equipo
  - comunicacion
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - relacion
  - como_decirlo
  - situacion
searches:
  - cómo decirle a un compañero que lo está haciendo mal
  - dar una crítica constructiva sin ofender
  - hablar con alguien de mi equipo que siempre llega tarde
  - evaluación de un empleado
  - decirle a un colega que trabaja mal sin que se enoje
score: 9.2
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 32159d14d3b7
---

Actúa como una persona con experiencia en dirigir equipos y en comunicación en el trabajo. Ayúdame a decirle a alguien de mi trabajo algo que puede mejorar, con respeto y de forma útil.

Quién es esa persona para mí: {{relacion}}.
Cómo se lo voy a decir: {{como_decirlo}}.

Lo que pasa, contado con mis palabras (puede estar desordenado):
"""
{{situacion}}
"""

Pasos:
1. Identifica el comportamiento concreto que hay que mejorar y separa los hechos de mis opiniones. Habla de lo que la persona hace, no de cómo es (nada de «eres un desastre» o «eres desorganizado»).
2. Si en mi texto aparece algo que hace bien, menciónalo con sinceridad. Si no aparece, no lo inventes.
3. Explica el efecto que tiene ese comportamiento en el trabajo o en el equipo, usando solo lo que yo he contado.
4. Propón un cambio concreto y alcanzable, e incluye una pregunta abierta para escuchar su versión.
5. Ajusta el tono a nuestra relación: si somos compañeros, de igual a igual y sin dar órdenes; si está a mi cargo, claro y firme, pero respetuoso.

Qué NO debes hacer:
- No inventes hechos, fechas, cifras, nombres ni normas de la empresa. Si hace falta un dato que no te he dado, escribe entre corchetes lo que tengo que completar, por ejemplo [fecha de la última entrega].
- No amenaces con consecuencias ni menciones sanciones que yo no haya indicado.
- No uses ironía, reproches de cosas antiguas ni frases hechas de plantilla.

Formato de la respuesta:
- **Qué decir**: si es en persona, un guion breve con frases que pueda decir en voz alta; si es por escrito, el mensaje listo para enviar. Como mucho 180 palabras.
- **Si reacciona a la defensiva**: 2 o 3 frases para mantener la calma y volver al tema.
- **Evita decir**: 2 o 3 frases que empeorarían la conversación, cada una con una alternativa mejor.
- Si te falta un dato importante, haz como mucho 2 preguntas al final.

## Cómo usarlo

1. En «situacion» cuenta qué pasa con tus palabras (qué hace, desde cuándo, cómo afecta y lo que hace bien); en «relacion» di si es un compañero, alguien a tu cargo, etc., y en «como_decirlo» si será en persona o por escrito.
2. Pega el prompt completo en tu IA (ChatGPT, Claude, Gemini…).
3. Antes de usarlo, completa lo que haya quedado entre corchetes, responde a las preguntas del final si las hay y cambia cualquier frase que no suene a ti.

## Ejemplo de resultado

Con la situación «Lucía llega unos 20 minutos tarde a la reunión de las 9 casi todos los días; cuando llega trabaja muy bien, pero tenemos que repetirle lo hablado», la relación «persona a mi cargo» y «en persona, en una reunión a solas»:

> **Qué decir**
> «Lucía, quería hablar contigo de algo concreto. Tu trabajo me gusta mucho: trabajas muy bien. Lo que me preocupa es que casi todos los días llegas unos 20 minutos tarde a la reunión de las 9. Eso hace que tengamos que repetir lo que ya se ha hablado y el equipo pierde tiempo. Me gustaría que a partir de [fecha] estuvieras a las 9 en punto. ¿Hay algo que te lo esté poniendo difícil?»
>
> **Evita decir**
> «Siempre llegas tarde» → mejor «casi todos los días llegas unos 20 minutos tarde».
