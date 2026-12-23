---
type: prompt
title: Escribir un email de seguimiento
description: Escribe un recordatorio amable cuando alguien no te ha contestado, sin sonar pesado.
category: work
tags:
  - email
  - seguimiento
  - recordatorio
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - destinatario
  - mensaje_anterior
  - lo_que_necesito
searches:
  - no me contestan el correo, ¿qué les escribo?
  - recordar a un cliente que me debe una respuesta
  - insistir sin parecer pesado
  - volver a escribir después de una entrevista
  - llevo días sin noticias del cliente, cómo le escribo
score: 9.5
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 369b81556e70
---

Actúa como una persona experta en comunicación profesional. Escribe un email de seguimiento para alguien que no me ha contestado. Tiene que ser un recordatorio amable, que no suene pesado ni a reproche.

A quién escribo y qué relación tenemos: {{destinatario}}

Lo que le envié (o un resumen) y cuándo, si lo sé:
"""
{{mensaje_anterior}}
"""

Qué necesito que haga ahora: {{lo_que_necesito}}

Cómo tiene que ser el email:
1. Propón un asunto corto y claro.
2. Empieza con un saludo cordial y recuerda en una frase de qué hablamos. No reproches el silencio: nada de «como no me has contestado…» ni «te lo vuelvo a recordar».
3. Pide una sola cosa concreta y fácil de responder. Si encaja, ofrece una salida sencilla, por ejemplo una llamada breve o que me diga si ya no le interesa.
4. Cierra con amabilidad, sin presionar ni poner ultimátums.
5. No inventes nada que no esté en mis datos: ni fechas, ni plazos, ni importes, ni nombres, ni detalles de lo que hablamos. Si hace falta uno, escribe entre corchetes lo que tengo que completar, por ejemplo [fecha de la entrevista] o [tu nombre].
6. Adapta el trato (tú o usted) a la relación que te he contado. Como mucho 120 palabras, con frases cortas y sin frases hechas de plantilla.

Devuelve solo el asunto y el texto del email, listos para enviar. Si falta algún dato importante, añade al final una línea que empiece por «Para completar:» con lo que debo revisar.

## Cómo usarlo

1. En «destinatario» di a quién escribes y qué relación tienes con esa persona; en «mensaje anterior» pega lo que enviaste o un resumen, y en «lo que necesito» qué quieres que haga.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…).
3. Antes de enviarlo, completa lo que haya quedado entre corchetes y comprueba que las fechas y los detalles son los reales.

## Ejemplo de resultado

Con el destinatario «Laura Méndez, responsable de selección que me entrevistó», un resumen de la entrevista para el puesto de administrativo y la petición «saber si siguen contando conmigo»:

> **Asunto:** Seguimiento de mi entrevista para el puesto de administrativo
>
> Hola, Laura:
>
> Espero que estés bien. Te escribo para retomar la entrevista que tuvimos el [fecha de la entrevista] para el puesto de administrativo. Sigo con muchas ganas de formar parte del equipo.
>
> ¿Podrías decirme si el proceso sigue abierto y cuáles serían los próximos pasos? Si ya eligieron a otra persona, también te agradecería saberlo.
>
> Gracias por tu tiempo.
>
> Un saludo,
> [tu nombre]
