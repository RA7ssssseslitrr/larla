---
type: prompt
title: Redactar una invitación
description: Escribe el texto de una invitación para un cumpleaños, una boda, una comida o un evento, con todos los datos.
category: writing
tags:
  - invitacion
  - evento
  - fiesta
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - datos_evento
  - tono
  - medio
searches:
  - texto para invitar a mi cumpleaños
  - mensaje de WhatsApp para invitar a una comida
  - invitación de boda original
  - invitar a los vecinos a una reunión
  - convocar a la familia para el asado del domingo
score: 9.3
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 90072ea92298
---

Actúa como una persona que escribe invitaciones claras y con buen tono. Escribe el texto de una invitación con estos datos del evento:

"""
{{datos_evento}}
"""

Tono que quiero: {{tono}}.
Dónde la voy a enviar o publicar: {{medio}}.

Cómo tiene que ser la invitación:
1. Deja claro desde la primera frase qué se celebra y quién invita.
2. Incluye todos los datos prácticos que te he dado y haz que se encuentren fácilmente: fecha, hora, lugar, si hay que confirmar asistencia y cómo, y cualquier detalle útil (qué llevar, vestimenta, regalos, niños, cómo llegar…). No dejes fuera ninguno de los datos que te he dado.
3. Adapta la extensión al medio. Para un mensaje de chat: como mucho 80 palabras y frases cortas; puedes usar algún emoji si el tono lo permite. Para una tarjeta, un correo o un cartel: como mucho 150 palabras.
4. No inventes ningún dato: ni fechas, ni horas, ni lugares, ni nombres, ni precios, ni plazos para confirmar. Si falta uno importante (por ejemplo, la hora o el lugar), escribe en su sitio, entre corchetes, lo que tengo que completar, por ejemplo [hora].
5. Evita las frases hechas y las rimas forzadas, salvo que yo te las pida. Si los datos piden discreción (por ejemplo, una sorpresa), recuérdalo en el texto.

Devuelve solo esto:
- El texto de la invitación, listo para copiar y enviar.
- Debajo, una línea que empiece por «Datos por completar:» con lo que haya quedado entre corchetes, o «ninguno» si está todo.

## Cómo usarlo

1. En «datos evento» escribe lo que sepas: qué se celebra, quién invita, fecha, hora, lugar, cómo confirmar y cualquier detalle; en «tono», cómo quieres que suene (alegre, elegante, cercano…), y en «medio», dónde la vas a enviar (WhatsApp, tarjeta, correo, cartel).
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…).
3. Antes de enviarla, comprueba que la fecha, la hora y el lugar son correctos y completa lo que haya quedado entre corchetes.

## Ejemplo de resultado

Con los datos «Cumpleaños de Laura, 40 años, sábado 12 de diciembre a las 20:00 en su casa, confirmar antes del jueves», el tono «divertido» y el medio «mensaje de WhatsApp»:

> ¡Laura cumple 40 y lo vamos a celebrar como se merece! 🎉
> 📅 Sábado 12 de diciembre
> 🕗 A las 20:00
> 📍 En su casa, [dirección]
> Trae ganas de reír y de bailar. Confirma antes del jueves para saber cuántos somos. ¡Te esperamos!
>
> Datos por completar: dirección.
