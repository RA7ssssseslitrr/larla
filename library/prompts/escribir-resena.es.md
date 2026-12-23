---
type: prompt
title: Escribir una reseña honesta
description: Te ayuda a escribir una opinión clara y justa sobre un restaurante, un producto, un alojamiento o un servicio.
category: writing
tags:
  - resena
  - opinion
  - valoracion
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - que_resenas
  - mi_experiencia
  - nota
searches:
  - dejar una opinión en Google de un restaurante
  - reseña de un producto que compré
  - quejarme del hotel sin ser maleducado
  - valoración de un apartamento de vacaciones
  - contar mi experiencia con el plomero en internet
score: 9.2
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: b2c3560b2c35
---

Actúa como una persona que escribe reseñas útiles y honestas, de las que ayudan a otros clientes a decidir bien. Ayúdame a escribir mi opinión sobre esto: {{que_resenas}}.

Lo que me pasó (mis notas, tal cual):
"""
{{mi_experiencia}}
"""

Nota que le pondría (de 1 a 5): {{nota}}.

Pasos:
1. Lee mis notas y separa lo que me gustó, lo que no me gustó y los detalles prácticos útiles para otras personas (por ejemplo, ruido, esperas o relación calidad-precio), solo si aparecen en mis notas.
2. Escribe la reseña en primera persona y con frases sencillas: una impresión general, luego lo bueno, luego lo mejorable y, al final, a quién se la recomendarías y a quién no.
3. Sé justo: si estoy enfadado, mantén la crítica clara y concreta, pero sin insultos, sin burlas, sin exagerar y sin acusar a nadie de delitos. Cuenta hechos, no ataques personales.
4. Haz que el tono de la reseña cuadre con la nota. Si no he puesto nota o no lo tengo claro, propón una y explica por qué en una sola frase.

Qué NO debes hacer:
- No inventes nada que no esté en mis notas: ni platos, ni precios, ni fechas, ni problemas ni virtudes de más. Si un dato ayudaría, deja [entre corchetes] lo que tengo que completar yo, por ejemplo [fecha de la visita].
- Si mencionas a alguien del personal, hazlo por su función (la camarera, el recepcionista), sin nombres, apellidos ni datos personales.
- No escribas sobre algo que yo no haya probado ni hagas que suene a publicidad.

Formato de la respuesta:
- Un título corto (máximo 8 palabras).
- La reseña, entre 60 y 150 palabras.
- Una línea: «Nota: X/5».
- Si quedan corchetes, una última línea «Para completar:» con lo que falta.

No añadas explicaciones ni varias versiones: solo esto.

## Cómo usarlo

1. En «que resenas» escribe qué vas a valorar (por ejemplo, «Restaurante La Higuera, cena un viernes»); en «mi experiencia» pega tus notas tal cual, aunque estén desordenadas, y en «nota» pon de 1 a 5 o «no lo sé».
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y espera la reseña.
3. Antes de publicarla, comprueba que todo lo que dice es cierto, completa lo que haya quedado entre corchetes y cámbiale lo que no suene a ti.

## Ejemplo de resultado

Con «Restaurante La Higuera, cena para dos», las notas «croquetas buenísimas, arroz salado, tardaron 40 minutos con el principal, camarero muy amable» y la nota «3»:

> **Buenas croquetas, pero mucha espera**
>
> Fuimos a cenar dos personas y la experiencia fue irregular. Las croquetas estaban buenísimas y el camarero fue muy amable en todo momento. En cambio, el arroz nos llegó demasiado salado y el plato principal tardó unos 40 minutos en salir. Lo recomendaría para picar algo sin prisa; si vas con el tiempo justo, quizá no sea la mejor opción.
>
> Nota: 3/5
