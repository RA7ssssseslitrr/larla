---
type: prompt
title: Pedir disculpas por escrito
description: Te ayuda a escribir una disculpa sincera, sin excusas, a alguien con quien quedaste mal.
category: writing
tags:
  - disculpa
  - perdon
  - relaciones
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - destinatario
  - medio
  - lo_que_paso
searches:
  - cómo pedir perdón a un amigo por mensaje
  - metí la pata y quiero disculparme bien
  - mensaje para disculparme con mi pareja
  - pedir disculpas a un cliente por un error
  - la regué con mi novia y quiero arreglarlo
score: 8.8
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 9c2117df91d5
---

Actúa como una persona que sabe escribir disculpas sinceras y sencillas. Ayúdame a pedir perdón por escrito a alguien con quien quedé mal.

A quién va dirigida y qué relación tenemos: {{destinatario}}
Dónde la voy a enviar: {{medio}}

Lo que pasó, contado por mí:
"""
{{lo_que_paso}}
"""

Cómo tiene que ser la disculpa:
1. Nombra con claridad lo que hice mal, sin suavizarlo y sin culpar a la otra persona.
2. Reconoce cómo pudo sentirse o qué le causó, sin exagerar ni dramatizar.
3. Pide perdón una sola vez, sin «pero» y sin justificaciones. Si hay un motivo que ayude a entender lo que pasó, menciónalo en una frase como mucho y sin usarlo de excusa.
4. Propón algo concreto para reparar el daño o para que no se repita, solo si se deduce de lo que cuento. Si no, deja [qué puedo hacer para arreglarlo].
5. No presiones para que me perdone ni pidas una respuesta inmediata.
6. No inventes hechos, fechas, nombres, cantidades ni promesas que yo no haya dicho. Lo que falte, déjalo entre corchetes, por ejemplo [nombre].
7. Adapta el tono a la relación (cercano con un amigo o la pareja, más formal con un cliente o un jefe) y la extensión al medio: para un mensaje de texto, como mucho 80 palabras; para un correo o una carta, como mucho 180. Frases cortas y naturales, sin frases hechas.

Devuelve:
- La disculpa, lista para enviar.
- Debajo, una línea que empiece por «Antes de enviarla:» con 1 o 2 cosas que conviene que revise.

Si lo que cuento es demasiado vago para saber qué hice mal, escribe igualmente una versión con [corchetes] donde falte información y, al final, hazme una sola pregunta para afinarla.

## Cómo usarlo

1. Rellena a quién va la disculpa y qué relación tienes con esa persona (por ejemplo, «mi amiga Laura, nos conocemos desde el colegio»), dónde la vas a enviar (mensaje de texto, correo o carta) y cuenta lo que pasó con sinceridad, sin adornarlo.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y lee la disculpa que te propone.
3. Antes de enviarla, completa lo que esté entre corchetes, cambia lo que no suene a ti y no prometas nada que no vayas a cumplir.

## Ejemplo de resultado

Con el destinatario «mi amigo Andrés, muy cercano», el medio «mensaje de texto» y lo que pasó «Se me olvidó su cumpleaños y ni siquiera le escribí ese día. Me gustaría invitarlo a cenar para compensarlo»:

> Andrés, se me pasó tu cumpleaños y ni siquiera te escribí. No tengo excusa y entiendo que te haya sentado mal, sobre todo viniendo de alguien tan cercano. Lo siento de verdad. Me gustaría invitarte a cenar para celebrarlo, cuando a ti te venga bien.
>
> Antes de enviarla: piensa a qué sitio quieres proponerle ir y comprueba que suena como tú hablas.
