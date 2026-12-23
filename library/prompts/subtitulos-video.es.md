---
type: prompt
title: Subtítulos para un vídeo
description: Pasa a texto lo que se dice en tu vídeo, lo corrige y lo corta en frases cortas listas para subtítulos, también traducidos a otro idioma.
category: images-video
tags:
  - subtitulos
  - transcribir
  - traducir
  - video
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - texto_video
  - donde_se_publica
  - idioma_traduccion
searches:
  - poner letras a mi video
  - sacar el texto de lo que hablo en un video
  - subtítulos en inglés para un video en español
  - que se lea lo que digo en mis reels
  - que salga escrito lo que dicen en mi grabación para personas sordas
score: 9
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 65092fcb6f1b
---

Actúa como una persona experta en subtitulado de vídeos. Te paso lo que se dice en mi vídeo. Puede ser una transcripción automática con errores y sin puntos ni comas.

Texto del vídeo:
"""
{{texto_video}}
"""

Dónde se va a ver el vídeo: {{donde_se_publica}}.
Idioma al que traducir los subtítulos: {{idioma_traduccion}}. Si pone «ninguno», no traduzcas.

Pasos:
1. Corrige el texto: pon puntuación y mayúsculas, y arregla solo las palabras mal transcritas que se entienden con claridad por el contexto. Quita muletillas («eh», «este», «o sea»…) y repeticiones que no aportan nada. No cambies el sentido ni añadas nada que no se diga en el vídeo.
2. Si una palabra, un nombre o una cifra no se entiende o te deja dudas, no la adivines. Márcala así: [¿palabra?].
3. Corta el texto en subtítulos. Cada subtítulo es una frase o un trozo de frase con sentido, de 1 o 2 líneas. Para vídeo vertical (reels, historias, vídeos cortos), líneas de unos 30 caracteres como mucho. Para vídeo horizontal, unos 40. No separes en dos líneas palabras que van juntas, como «la» y «casa».
4. Si el texto trae tiempos (por ejemplo, 00:01:05), respétalos y entrega los subtítulos en formato SRT. Si no los trae, no inventes tiempos: solo numera los subtítulos.
5. Traduce los subtítulos al idioma pedido, de forma natural y no palabra por palabra. Usa la misma numeración y mantén las líneas igual de cortas.

Formato de la respuesta:
- «Subtítulos en el idioma original»: los subtítulos numerados.
- «Subtítulos traducidos»: los mismos subtítulos con la misma numeración (solo si hay que traducir).
- «Para revisar»: una lista corta con las palabras dudosas y los cambios importantes que has hecho.

No añadas introducciones ni explicaciones fuera de estas tres partes.

## Cómo usarlo

1. En «texto video» pega lo que se dice en tu vídeo: sirve la transcripción automática de tu aplicación de edición o de la red social, aunque tenga errores. En «donde se publica» escribe, por ejemplo, «reel vertical» o «vídeo horizontal en YouTube», y en «idioma traduccion» el idioma que quieras o «ninguno».
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y copia los subtítulos que te devuelva en tu aplicación de edición de vídeo.
3. Antes de publicar, mira la lista «Para revisar», escucha el vídeo para resolver lo que quedó entre corchetes y ajusta en la aplicación el momento en que aparece cada subtítulo.

## Ejemplo de resultado

Con la transcripción automática de un reel de cocina («hola eh hoy les enseño a hacer una tortilla de papas en 10 minutos…»), «reel vertical» e «inglés»:

> **Subtítulos en el idioma original**
>
> ```
> 1
> Hola. Hoy les enseño
> a hacer una tortilla de papas
>
> 2
> en 10 minutos.
> ```
>
> **Subtítulos traducidos**
>
> ```
> 1
> Hi! Today I'll show you
> how to make a potato omelette
>
> 2
> in 10 minutes.
> ```
>
> **Para revisar**
> - He quitado las muletillas «eh» y «bueno».
