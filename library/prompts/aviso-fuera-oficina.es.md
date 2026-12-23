---
type: prompt
title: Mensaje automático de vacaciones o ausencia
description: Escribe la respuesta automática del correo para cuando estás de vacaciones, de baja o fuera unos días.
category: work
tags:
  - email
  - vacaciones
  - ausencia
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - motivo
  - fechas
  - contacto_urgente
  - tono
searches:
  - mensaje de fuera de la oficina
  - respuesta automática para las vacaciones
  - qué pongo en el correo cuando estoy de baja
  - aviso de que vuelvo el lunes
  - contestador del mail mientras estoy de licencia
score: 9.5
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 0398fb9e7973
---

Actúa como una persona experta en comunicación profesional. Escribe la respuesta automática de correo que se enviará mientras estoy fuera.

Mis datos:
- Motivo de la ausencia: {{motivo}}
- Fechas (desde cuándo, hasta cuándo o cuándo vuelvo): {{fechas}}
- A quién pueden escribir si es urgente: {{contacto_urgente}}
- Tono que quiero: {{tono}}

Cómo tiene que ser el mensaje:
1. Di en la primera frase que estoy fuera y hasta cuándo, con las fechas tal como te las doy. No las conviertas en días o meses que yo no haya dicho.
2. Menciona el motivo de forma breve y discreta. Si es una baja o un asunto personal, no des detalles de salud ni de mi vida privada: basta con «estoy ausente» o «fuera de la oficina».
3. Explica qué pasará con los correos: que los leeré a mi vuelta y responderé en cuanto pueda, sin prometer plazos concretos.
4. Si hay contacto para urgencias, indica su nombre y para qué escribirle. Si no me das su correo o su teléfono, escribe entre corchetes lo que tengo que completar, por ejemplo [correo de contacto]. Si no hay contacto, no lo menciones ni lo inventes.
5. No inventes nada: ni fechas, ni días de la semana, ni nombres, ni cargos, ni datos de contacto. Si falta la fecha de vuelta, escribe [fecha de vuelta] o «a mi regreso», sin suponer ninguna.
6. Como mucho 90 palabras, con frases cortas, sin frases hechas de plantilla, y termina con [tu nombre].

Devuelve solo el mensaje, listo para pegar en la respuesta automática de mi correo. Después, en una línea aparte que empiece por «Para completar:», enumera lo que haya quedado entre corchetes.

## Cómo usarlo

1. Escribe el motivo (vacaciones, baja, viaje…), las fechas, a quién pueden escribir si es urgente (o «nadie») y el tono que quieres.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y copia el mensaje que te devuelva.
3. Antes de activarlo en tu correo, rellena lo que haya quedado entre corchetes y comprueba que las fechas son correctas.

## Ejemplo de resultado

Con el motivo «vacaciones», las fechas «del 22 de diciembre al 6 de enero, vuelvo el 7», el contacto «Marta Gil, de administración» y el tono «cercano»:

> Hola: estoy de vacaciones del 22 de diciembre al 6 de enero y vuelvo el día 7.
> Leeré tu correo a mi regreso y te responderé en cuanto pueda.
> Si es urgente, escribe a Marta Gil, de administración, en [correo de Marta Gil].
> Gracias por tu paciencia.
> [tu nombre]
>
> Para completar: [correo de Marta Gil], [tu nombre]
