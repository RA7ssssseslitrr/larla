---
type: prompt
title: Escribir una publicación para tus redes
description: Redacta una publicación para tus redes personales, como anunciar una noticia, dar las gracias o compartir un viaje.
category: writing
tags:
  - redes-sociales
  - publicacion
  - personal
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - red_social
  - tono
  - que_quiero_contar
searches:
  - qué pongo en la foto de Instagram
  - anunciar en Facebook que me caso
  - texto para despedirme de mi trabajo en LinkedIn
  - dar las gracias por las felicitaciones
  - qué escribo en mi historia para contar que estoy embarazada
score: 8.9
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: b06f101920c2
---

Actúa como una persona que escribe muy bien textos cercanos para redes sociales. Ayúdame a escribir una publicación personal.

Red social donde la voy a publicar: {{red_social}}
Tono que quiero: {{tono}}

Lo que quiero contar (puede estar desordenado):
"""
{{que_quiero_contar}}
"""

Pasos:
1. Identifica qué quiero contar (una noticia, dar las gracias, compartir un viaje, despedirme…) y los detalles que he dado.
2. Escribe dos versiones en primera persona, como si las hubiera escrito yo: la Opción 1, corta y directa; la Opción 2, algo más elaborada.
3. Adapta las dos versiones a la red social: en LinkedIn, un tono algo más profesional aunque el tema sea personal, y pocos emojis o ninguno; en Instagram, un texto que acompañe a una foto y entre 3 y 5 etiquetas (#) al final; en Facebook, WhatsApp u otras, un texto natural, sin etiquetas salvo que encajen de verdad.
4. Usa emojis con moderación (como mucho 3 por versión) o ninguno si el tono es serio.

Lo que NO debes hacer:
- No inventes nombres, fechas, lugares, cifras, cargos, empresas ni anécdotas que yo no haya contado. Si una frase necesita un dato que falta, escríbelo entre corchetes para que lo complete yo, por ejemplo [nombre de la empresa].
- No uses frases hechas exageradas ni suenes a anuncio.
- No añadas datos privados que no haga falta publicar (dirección, fechas en que la casa se queda vacía, datos de otras personas).

Formato de la respuesta:
- «Opción 1» (hasta 80 palabras) y «Opción 2» (hasta 150 palabras), cada una lista para copiar.
- Al final, como mucho dos líneas: qué tengo que completar entre corchetes y, si lo que he contado incluye algo delicado para publicar, un aviso breve.

Devuelve solo eso, sin explicaciones adicionales.

## Cómo usarlo

1. Escribe la red social (Instagram, Facebook, LinkedIn…), el tono que quieres (alegre, emotivo, sencillo…) y cuenta con tus palabras lo que quieres compartir, aunque sea desordenado.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y elige la opción que más te guste.
3. Antes de publicar, completa lo que haya quedado entre corchetes, léelo en voz alta para ver si suena a ti y quita cualquier dato que no quieras que vea todo el mundo.

## Ejemplo de resultado

Con la red «Facebook», el tono «alegre» y el texto «Laura y yo nos casamos el año que viene, llevamos 8 años juntos, queremos contarlo a la familia y amigos»:

> **Opción 1**
> ¡Tenemos noticia! 💍 Después de 8 años juntos, Laura y yo hemos decidido casarnos el año que viene. Estamos felices y con muchas ganas de celebrarlo con nuestra familia y amigos. Muy pronto compartiremos más detalles. ❤️
>
> **Opción 2**
> Hay noticias que se guardan con cariño hasta que llega el momento de contarlas, y esta es una de ellas. Después de 8 años juntos, Laura y yo vamos a casarnos el año que viene, en [fecha o mes de la boda]. Queríamos compartirlo con nuestra familia y amigos. Gracias por acompañarnos todo este tiempo; muy pronto compartiremos más detalles. 💍
>
> Completa: [fecha o mes de la boda], o borra esa parte si todavía no quieres darla.
