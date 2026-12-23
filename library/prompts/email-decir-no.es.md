---
type: prompt
title: Decir que no por email sin quedar mal
description: Te ayuda a rechazar una petición, un encargo o una invitación de trabajo con tacto y sin dar mil explicaciones.
category: work
tags:
  - email
  - decir-no
  - rechazar
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - mensaje_recibido
  - quien_lo_pide
  - motivo
  - alternativa
searches:
  - cómo decir que no a mi jefe
  - rechazar un trabajo extra con educación
  - no puedo aceptar el encargo, ¿cómo lo digo?
  - decir que no a un cliente sin perderlo
  - me piden otro proyecto y no tengo tiempo, cómo me niego
score: 9.2
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 89ee78b9328c
---

Actúa como una persona con mucha experiencia escribiendo emails de trabajo. Ayúdame a decir que no a una petición con tacto, sin quedar mal y sin dar mil explicaciones.

Mensaje que he recibido:
"""
{{mensaje_recibido}}
"""

Quién me lo pide: {{quien_lo_pide}}
Por qué digo que no (si pone «prefiero no explicarlo», no des ningún motivo): {{motivo}}
Lo que sí puedo ofrecer (si pone «ninguna», no ofrezcas nada): {{alternativa}}

Pasos:
1. Lee el mensaje y detecta qué me piden exactamente. Si piden varias cosas y mis datos solo hablan de una, di que no a esa y, para lo demás, deja entre corchetes lo que tengo que decidir yo, por ejemplo [¿acepto o no lo del jueves?].
2. Escribe un email que agradezca o reconozca la petición en una frase y diga que no de forma clara desde el principio, sin rodeos ni «quizás» que dejen la puerta abierta.
3. Da como mucho una razón breve, y solo si yo la he dado. Si prefiero no explicarlo, di que no sin justificarte.
4. Si he indicado una alternativa concreta, ofrécela tal cual. Si no hay ninguna o es vaga, no la inventes: como mucho deja [alternativa que puedo ofrecer] para que la complete yo.
5. Cierra en tono cordial, cuidando la relación. Adapta el tono a quién lo pide: más respetuoso con un jefe o un cliente, más cercano con un compañero.

Qué NO debes hacer:
- No inventes motivos, fechas, plazos, nombres ni compromisos que no estén en mis datos. Si hace falta uno, escríbelo entre corchetes, por ejemplo [fecha].
- No pidas perdón más de una vez ni te justifiques en exceso.
- No uses frases de plantilla ni excusas falsas.

Formato de la respuesta:
- Primera línea: «Asunto: …».
- Después, el email listo para enviar, de entre 60 y 130 palabras.
- Al final, separado por una línea en blanco, un consejo de una sola frase si ves algún riesgo (por ejemplo, que convenga decirlo también en persona). Nada más.

## Cómo usarlo

1. Pega el mensaje que te han enviado en «mensaje recibido», indica quién te lo pide, tu motivo (o escribe «prefiero no explicarlo») y lo que sí puedes ofrecer (o escribe «ninguna»).
2. Copia el prompt completo y pégalo en tu IA (ChatGPT, Claude, Gemini…).
3. Antes de enviarlo, completa lo que haya quedado entre corchetes y comprueba que el email no promete nada que no quieras hacer.

## Ejemplo de resultado

Con un mensaje de la jefa pidiendo preparar la presentación del viernes, el motivo «estoy con el cierre del informe trimestral» y la alternativa «puedo revisarla el jueves por la tarde»:

> Asunto: Re: Presentación del viernes
>
> Hola, Marta:
>
> Gracias por pensar en mí para la presentación del viernes. Esta vez no puedo encargarme de prepararla: estoy con el cierre del informe trimestral y es lo que tengo que priorizar ahora.
>
> Lo que sí puedo hacer es revisarla el jueves por la tarde, para que quien la prepare tenga una segunda opinión antes de presentarla. Si te parece bien, avísame y me organizo para ese rato.
>
> Un saludo,
> [tu nombre]
>
> Consejo: si la presentación es urgente para Marta, comentárselo también en persona suavizará el no.
