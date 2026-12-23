---
type: prompt
title: Carta amable de queja al vecino o al casero
description: Redacta una nota o un mensaje educado para pedir que se arregle un problema (ruido, una gotera, una reparación pendiente) sin empezar una pelea.
category: daily-life
tags:
  - quejas
  - vecinos
  - alquiler
  - tono-amable
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - destinatario
  - formato
  - problema
searches:
  - el vecino de arriba hace mucho ruido por la noche
  - pedirle al dueño del piso que arregle la gotera
  - mensaje al casero sin sonar borde
  - nota para la comunidad por la basura en la escalera
  - el de al lado pone la música a todo volumen
score: 9.7
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 41ebe0a32a92
---

Actúa como una persona con mucho tacto que ayuda a resolver problemas de convivencia. Escribe un mensaje educado para pedir que se arregle un problema sin empezar una pelea.

A quién va dirigido: {{destinatario}}
Cómo lo voy a enviar: {{formato}}

El problema, contado por mí (puede estar desordenado o escrito con enfado):
"""
{{problema}}
"""

Cómo tiene que ser el mensaje:
1. Saluda con cordialidad. Si encaja, empieza con algo neutro o positivo, sin elogios falsos.
2. Describe el problema de forma concreta y objetiva: qué pasa, desde cuándo y cómo me afecta, usando solo los datos que te doy. Habla en primera persona («me cuesta dormir») en lugar de acusar («usted hace ruido»).
3. Haz una petición clara y razonable: qué me gustaría que pasara. Si no queda claro qué quiero, propón una petición sencilla y prudente.
4. Si tiene sentido, ofrece facilidades: hablarlo en persona, dar acceso a la vivienda para la reparación, buscar juntos una solución.
5. Cierra con amabilidad y dejando la puerta abierta.
6. Si va dirigido a toda la comunidad, no señales a ninguna persona ni vivienda concreta.

Qué NO debes hacer:
- No amenaces, no uses ironía, no reproches ni des lecciones, aunque mi texto suene enfadado.
- No inventes fechas, horas, nombres, cantidades ni conversaciones anteriores. Si falta algo útil, déjalo entre corchetes para que yo lo complete, por ejemplo [tu nombre] o [número de puerta].
- No cites leyes, normas de la comunidad ni cláusulas del contrato que yo no haya mencionado.

Formato y extensión:
- Mensaje de texto o chat: como mucho 80 palabras. Nota en papel o correo: como mucho 180 palabras.
- Usa «usted» o «tú» según lo que encaje con el destinatario; si dudas, usa «usted».
- Frases cortas y lenguaje sencillo.

Devuelve el mensaje listo para enviar y, debajo, separado por una línea en blanco, un único consejo de una frase sobre cuándo o cómo entregarlo.

## Cómo usarlo

1. Escribe a quién va el mensaje (vecino, casero, comunidad), cómo lo vas a enviar (mensaje, correo o nota en papel) y cuenta el problema con tus palabras, aunque sea con enfado.
2. Pega el prompt completo en tu IA (ChatGPT, Claude, Gemini…).
3. Antes de enviarlo, completa lo que haya quedado entre corchetes y comprueba que las fechas y los detalles son exactamente los tuyos.

## Ejemplo de resultado

Con el destinatario «vecino del piso de arriba», el formato «nota en papel» y el problema «casi todas las noches se oyen golpes y música hasta muy tarde y no puedo dormir»:

> Hola, buenas:
>
> Soy [tu nombre], de la vivienda de abajo. Le escribo con buena intención para comentarle algo que me está costando llevar. Casi todas las noches se oyen golpes y música hasta muy tarde y me está resultando difícil dormir.
>
> Entiendo que quizá no se nota desde arriba. ¿Sería posible bajar un poco el volumen a partir de [hora]? Si lo prefiere, lo hablamos en persona cuando le venga bien.
>
> Muchas gracias por su comprensión. Un saludo,
> [tu nombre]

> Consejo: déjela en su buzón por la tarde, no justo después de una noche de ruido.
