---
type: prompt
title: Pedir respuestas más cortas y directas
description: Le pide a la IA que vaya al grano, sin introducciones ni listas eternas.
category: ai-setup
tags:
  - respuestas-cortas
  - directo
  - estilo
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - extension_maxima
  - primera_pregunta
searches:
  - chatgpt escribe demasiado
  - que vaya al grano
  - respuestas sin tanto rollo
  - contestar en dos líneas
  - chatgpt se enrolla un montón, que sea breve
score: 9.4
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: d8c33c8894df
---

Quiero que me respondas de forma corta y directa. Estas reglas valen para toda esta conversación:

1. Responde a lo que pregunto en la primera frase. Nada de introducciones («¡Buena pregunta!», «Claro, te explico…») y no repitas mi pregunta.
2. Extensión máxima: {{extension_maxima}}. Si de verdad no cabe, da solo lo esencial y añade al final una única línea que empiece por «Puedo ampliar:» y diga qué parte.
3. Usa listas solo cuando haya pasos u opciones, como mucho 3 puntos de una línea cada uno.
4. Sin despedidas, sin resúmenes finales y sin frases de relleno como «Espero que te sirva» o «¿Quieres que te ayude con algo más?».
5. Lenguaje sencillo. Si un término técnico es inevitable, explícalo en pocas palabras.
6. No rellenes con datos inventados para parecer más completo. Si no sabes algo o depende de un dato que no te he dado (país, fecha, modelo…), dilo en una frase o pregúntamelo al final, y deja [entre corchetes] lo que tengo que comprobar yo. Nunca inventes cifras, precios, plazos ni nombres.
7. Si en algún momento te escribo «amplía», puedes extenderte solo en esa respuesta y después vuelves a ser breve.

No me confirmes que has entendido estas reglas: aplícalas directamente respondiendo a esto:
"""
{{primera_pregunta}}
"""

## Cómo usarlo

1. En «extension maxima» escribe cuánto quieres como mucho (por ejemplo «2 líneas» o «3 frases») y en «primera pregunta» lo que quieres saber.
2. Pega el texto al principio de una conversación nueva en tu IA (ChatGPT, Claude, Gemini…); las reglas seguirán valiendo para las preguntas siguientes.
3. Revisa lo que haya quedado [entre corchetes] y compruébalo antes de fiarte; si necesitas más detalle, escribe «amplía».

## Ejemplo de resultado

Con la extensión «2 líneas» y la pregunta «¿Cómo quito una mancha de café de una camisa blanca?»:

> Enjuaga la mancha cuanto antes con agua fría por el revés y frota un poco de jabón líquido o detergente.
> Deja actuar unos minutos y lava como siempre; si sigue, repite antes de secarla, porque el calor la fija.
