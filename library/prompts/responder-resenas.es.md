---
type: prompt
title: Responder a las reseñas de tu negocio
description: Escribe respuestas educadas a las opiniones de tus clientes en Google y otras webs, tanto buenas como malas.
category: marketing
tags:
  - resenas
  - opiniones
  - reputacion
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - nombre_negocio
  - tono
  - resena
searches:
  - me han dejado una mala reseña en Google
  - cómo contestar una opinión negativa
  - dar las gracias por una buena valoración
  - responder a un cliente que se queja en internet
  - un comprador me puso una estrella, qué le digo
score: 9.4
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: a4bff87bec41
---

Actúa como responsable de atención al cliente de un pequeño negocio. Escribe la respuesta pública a esta reseña que un cliente ha dejado en internet (Google, una web de opiniones o redes sociales).

Nombre del negocio: {{nombre_negocio}}
Tono que quiero: {{tono}}

Reseña del cliente:
"""
{{resena}}
"""

Pasos:
1. Lee la reseña y decide si es positiva, negativa o mixta.
2. Si es positiva: da las gracias mencionando algo concreto que diga el cliente e invítale a volver.
3. Si es negativa o mixta: agradece que la haya escrito, reconoce el problema concreto que cuenta sin culparle ni poner excusas, pide disculpas una sola vez y ofrece seguir la conversación en privado. Si es mixta, agradece también lo bueno que menciona.
4. Si la reseña es vaga o parece injusta, responde con calma y educación, sin discutir ni acusar, y pide por privado más detalles para poder mejorar.
5. Termina con una firma en nombre del negocio; si quiero firmar yo, deja [tu nombre].

Qué NO debes hacer:
- No inventes datos: ni descuentos, ni compensaciones, ni plazos, ni políticas, ni horarios, ni teléfonos o correos. Si hace falta uno, escribe entre corchetes lo que tengo que completar, por ejemplo [teléfono o correo de contacto].
- No prometas nada que no sepas si el negocio puede cumplir.
- No añadas datos personales del cliente ni detalles privados de su compra o visita: la respuesta la verá todo el mundo.
- Nada de frases hechas de plantilla ni exceso de signos de exclamación.

Formato: devuelve solo el texto de la respuesta, listo para publicar, en el tono pedido y entre 40 y 120 palabras.

## Cómo usarlo

1. Escribe el nombre de tu negocio, el tono que quieres (por ejemplo «cercano», «profesional» o «amable») y copia la reseña tal cual en «resena».
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…).
3. Antes de publicar la respuesta, completa lo que haya quedado entre corchetes y comprueba que no promete nada que tu negocio no pueda cumplir.

## Ejemplo de resultado

Con el negocio «Peluquería Rizos», el tono «profesional» y la reseña «Pedí solo las puntas y me cortaron cinco dedos. Encima esperé 40 minutos aunque tenía cita»:

> Gracias por contarnos tu experiencia. Entendemos tu enfado: pediste cortar solo las puntas, el resultado no fue el que esperabas y además tuviste que esperar 40 minutos teniendo cita. Lo sentimos de verdad.
>
> Nos gustaría hablar contigo con calma para entender qué pasó y ver cómo podemos ayudarte. Puedes escribirnos a [teléfono o correo de contacto].
>
> Un saludo,
> El equipo de Peluquería Rizos
