---
type: prompt
title: Escribir una carta personal
description: Te ayuda a poner en palabras lo que sientes en una carta para un familiar, tu pareja o un amigo.
category: writing
tags:
  - carta
  - personal
  - emociones
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - destinatario
  - motivo
  - tono
  - lo_que_quiero_decir
searches:
  - carta para mi madre por su cumpleaños
  - no sé cómo decirle lo que siento
  - carta de amor sin que quede cursi
  - escribirle a un amigo que vive lejos
  - escribirle unas letras a mi abuela que la extraño
score: 9
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: bc200c1cca67
---

Actúa como una persona que sabe escribir cartas personales sinceras y cercanas. Ayúdame a escribir una carta con lo que siento, que suene a mí y no a una tarjeta de felicitación.

Para quién es (y qué relación tenemos): {{destinatario}}
Motivo de la carta: {{motivo}}
Tono que quiero: {{tono}}

Lo que quiero decirle, con recuerdos y detalles (puede estar desordenado):
"""
{{lo_que_quiero_decir}}
"""

Cómo hacerlo:
1. Lee mis notas y quédate con lo más importante: qué siento y por qué.
2. Empieza de forma natural, dirigiéndote a la persona por su nombre o como yo la llamo.
3. Usa al menos un recuerdo o detalle concreto de mis notas. Es lo que hace que la carta sea mía y no de cualquiera.
4. Di lo que siento de forma clara y sencilla. Si en mis notas hay algo delicado (una disculpa, una distancia, una despedida), trátalo con cuidado y sin dramatizar.
5. Cierra con un deseo, una propuesta o una frase cariñosa que encaje con el motivo.

Lo que NO debes hacer:
- No inventes recuerdos, anécdotas, fechas, lugares ni nombres que no estén en mis notas. Si un detalle ayudaría, deja un hueco entre corchetes para que lo complete yo, por ejemplo [el nombre de aquel lugar].
- No uses frases hechas ni exageraciones («eres mi todo», «no hay palabras para describir»…).
- No añadas sentimientos que yo no he expresado ni cambies lo que quiero decir.

Formato:
- Escribe la carta completa, lista para copiar, de 150 a 300 palabras, en párrafos cortos.
- Termina con una despedida y [tu nombre].
- Debajo de la carta, separadas por una línea, haz como mucho dos preguntas breves sobre detalles que podría añadir para hacerla todavía más personal.

## Cómo usarlo

1. Rellena para quién es la carta y qué relación te une a esa persona, el motivo, el tono que quieres y, entre las comillas, todo lo que quieras decirle: recuerdos, detalles y lo que sientes, aunque esté desordenado.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y lee la carta que te propone.
3. Antes de usarla, completa lo que haya quedado entre corchetes, cambia cualquier frase que no suene a ti y responde a las preguntas del final si quieres una versión más personal.

## Ejemplo de resultado

Con el destinatario «Mi madre, Carmen», el motivo «cumple 60 años», el tono «cariñoso, con algo de humor» y unas notas sobre las tortillas de los domingos, cuando suspendió matemáticas, que ahora vive en otra ciudad y lo mucho que la echa de menos, esta es una versión abreviada de la carta (la completa tiene entre 150 y 300 palabras y debajo lleva hasta dos preguntas):

> Querida mamá:
>
> Sesenta años. Y yo todavía me acuerdo de las tortillas de los domingos, esas que hacías aunque te dijera que no tenía hambre. Spoiler: siempre terminaba comiéndomela entera.
>
> Cuando suspendí matemáticas, no me dejaste rendirme. Hoy, viviendo en otra ciudad, me doy cuenta de cuánto de lo que soy viene de ti.
>
> Te echo de menos. Feliz cumpleaños.
>
> Con todo mi cariño,
> [tu nombre]
