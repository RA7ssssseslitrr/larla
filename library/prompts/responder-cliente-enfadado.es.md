---
type: prompt
title: Responder a un cliente enfadado
description: Escribe una respuesta calmada y profesional a un cliente que se queja, sin inventar datos.
category: work
tags:
  - email
  - atencion-al-cliente
  - quejas
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - tono
  - mensaje_cliente
searches:
  - quiero responder a un cliente enfadado
  - contestar una queja por email
  - escribir un email difícil a un cliente
  - cómo pedir disculpas a un cliente
score: 9.5
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-26'
tested_hash: be9e358bd97e
---

Actúa como una persona experta en atención al cliente. Escribe la respuesta a este mensaje de un cliente que está enfadado.

Mensaje del cliente:
"""
{{mensaje_cliente}}
"""

Tono que quiero: {{tono}}.

Cómo tiene que ser la respuesta:
1. Empieza reconociendo el problema concreto que cuenta el cliente, sin culparle y sin poner excusas.
2. Pide disculpas una sola vez, de forma sincera y sin exagerar.
3. Propón un siguiente paso concreto y realista: qué vas a hacer tú y, si hace falta, qué necesitas del cliente.
4. No inventes ningún dato que no esté en el mensaje: ni plazos, ni importes, ni políticas, ni números de pedido. Si hace falta uno, escribe entre corchetes lo que tengo que completar yo, por ejemplo [número de pedido].
5. Como mucho 150 palabras, con frases cortas y sin frases hechas de plantilla.

Devuelve solo el texto de la respuesta, listo para enviar.

## Cómo usarlo

1. Copia el mensaje del cliente tal cual en el campo «mensaje cliente».
2. Escribe el tono que quieres, por ejemplo «cercano», «formal» o «amable».
3. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…). Antes de enviar la respuesta, completa lo que haya quedado entre corchetes.

## Ejemplo de resultado

Con el mensaje «Llevo dos semanas esperando mi pedido y nadie me contesta» y el tono «cercano»:

> Hola: tienes toda la razón en estar molesto. Llevas dos semanas esperando tu pedido y, encima, nadie te ha respondido. Lo siento de verdad. Hoy mismo reviso dónde está y te escribo antes de [hora] con lo que encuentre. Si me pasas el número de pedido, iré más rápido. Gracias por avisarnos, [tu nombre]
