---
type: prompt
title: Preparar una encuesta para tus clientes
description: Diseña unas pocas preguntas claras para saber qué opinan tus clientes y qué podrías mejorar.
category: marketing
tags:
  - encuesta
  - clientes
  - opiniones
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - mi_negocio
  - que_quiero_saber
  - donde_responden
searches:
  - preguntar a mis clientes qué les parece el servicio
  - encuesta de satisfacción corta
  - qué preguntas poner en un formulario de Google
  - saber por qué no vuelven los clientes
  - averiguar si a la gente le gusta lo que vendo
score: 9.2
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 82cc5612434c
---

Actúa como una persona experta en preparar encuestas para pequeños negocios. Prepara una encuesta corta para mis clientes.

Mi negocio:
"""
{{mi_negocio}}
"""

Qué quiero averiguar: {{que_quiero_saber}}
Dónde la van a responder: {{donde_responden}}

Cómo tienes que hacerlo:
1. Escribe entre 5 y 8 preguntas, no más, que se respondan en menos de 3 minutos.
2. Empieza por la pregunta más útil para lo que quiero averiguar y deja para el final lo opcional.
3. Mezcla tipos: escala del 1 al 5, opción múltiple y como mucho 2 preguntas abiertas. En cada pregunta indica el tipo entre paréntesis y, si tiene opciones, escríbelas.
4. Cada pregunta trata una sola idea, con palabras sencillas y sin empujar hacia una respuesta (nada de «¿Verdad que te encantó…?»).
5. Adapta las preguntas al lugar donde se responden: si es en papel o por mensaje, que sean fáciles de contestar ahí.
6. No pidas datos personales que no hagan falta. Si alguno es útil, márcalo como opcional.
7. No inventes productos, servicios, precios, premios ni descuentos que no te haya dado. Si para una opción necesitas un dato que no tienes, escribe entre corchetes lo que tengo que completar, por ejemplo [nombre del servicio].

Formato de la respuesta:
- Un título corto y una frase de introducción para los clientes: para qué es y cuánto tarda.
- Las preguntas numeradas, con su tipo y sus opciones.
- Una frase final de agradecimiento.
- Después, separado de la encuesta, 2 o 3 consejos breves para conseguir más respuestas y, si te falta información importante sobre mi negocio, como mucho 2 preguntas para mí.

No añadas nada más.

## Cómo usarlo

1. En «mi negocio» describe en dos o tres frases a qué te dedicas y qué ofreces; en «qué quiero saber» escribe tu duda principal (por ejemplo, por qué no vuelven los clientes) y en «dónde responden» indica si será un formulario en línea, papel, mensaje…
2. Pega el prompt con tus datos en tu IA (ChatGPT, Claude, Gemini…).
3. Antes de enviar la encuesta, completa lo que haya quedado entre corchetes, quita las preguntas que no te sirvan y respóndela tú una vez para comprobar que se entiende.

## Ejemplo de resultado

Con una peluquería de barrio que quiere saber «qué podemos mejorar del servicio» y una encuesta en un formulario en línea:

> **¿Cómo fue tu visita?**
> Queremos mejorar y tu opinión nos ayuda. Te llevará menos de 2 minutos.
>
> 1. En general, ¿qué tan satisfecho quedaste con tu última visita? (escala del 1 al 5)
> 2. ¿Qué servicio te hiciste? (opción múltiple: corte, color, peinado, [otro servicio])
> 3. ¿Cuánto esperaste desde tu hora de cita? (opción múltiple: nada, menos de 10 minutos, más de 10 minutos)
> 4. ¿Qué es lo primero que mejorarías? (abierta)
> 5. ¿Volverías a pedir cita con nosotros? (opción múltiple: sí, seguramente; no lo sé; seguramente no)
> 6. ¿Hay algo más que quieras contarnos? (abierta, opcional)
>
> ¡Gracias por tu tiempo! Nos ayuda mucho.
>
> **Consejos para tener más respuestas:** envíala el mismo día de la cita; explica que son menos de 2 minutos.
