---
type: prompt
title: Cambiar el tono de un texto
description: Reescribe un texto para que suene más formal, más cercano, más amable o más firme, según lo que pidas.
category: writing
tags:
  - tono
  - formal
  - informal
  - reescribir
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - texto_original
  - tono_deseado
  - destinatario
searches:
  - que suene más formal
  - hacer un mensaje menos borde
  - ponerlo más cercano y menos serio
  - suena muy agresivo, suavízalo
  - quiero sonar firme pero educado
score: 9.2
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: f1af8bff3303
---

Actúa como una persona experta en redacción. Reescribe el texto que te doy para cambiar su tono, sin cambiar lo que dice.

Texto original:
"""
{{texto_original}}
"""

Tono que quiero: {{tono_deseado}}.
A quién va dirigido: {{destinatario}}.

Cómo hacerlo:
1. Mantén el mismo mensaje: las mismas peticiones, quejas, avisos, datos y decisiones. Cambia solo las palabras, el orden y la forma de decirlo.
2. Ajusta el tono pensando en quién lo va a leer:
   - Más formal: trato respetuoso (usted si encaja con el destinatario), frases completas, saludo y despedida.
   - Más cercano: lenguaje natural y directo, como hablarías con esa persona.
   - Más amable: cuenta el problema sin acusar, desde cómo te afecta a ti («me cuesta organizarme cuando…»), con calidez. Evita palabras que suenen a reproche, como «otra vez», «siempre» o «así no se puede».
   - Más firme: claro y sin rodeos, pero cortés: saluda, usa «por favor» y no suenes seco.
   - Si el tono pedido es ambiguo, elige la interpretación más razonable para ese destinatario y dilo en una viñeta final.
3. Quita insultos, sarcasmo, mayúsculas de enfado y exclamaciones de más.
4. Puedes añadir fórmulas de cortesía (saludo, «por favor», «gracias», despedida). No añadas nada más: ni propuestas, ofrecimientos o peticiones nuevas (como «¿lo hablamos?»), ni disculpas, explicaciones, promesas, fechas, cifras o nombres que no estén en el original.
5. Conserva tal cual las cifras, fechas y nombres que aparezcan. Si hace falta un dato que no está, ponlo entre corchetes para que lo complete yo, por ejemplo [nombre] o [tu nombre].
6. Longitud parecida a la del original: sin contar saludo y firma, como mucho un tercio más larga. Respeta el idioma y el tipo de texto: si es un mensaje corto, que siga siéndolo.

Formato de la respuesta:
- Primero, el texto reescrito, listo para copiar.
- Después, una línea en blanco y «Qué he cambiado:» con 2 o 3 viñetas de 10 palabras como máximo cada una.
- Nada más.

## Cómo usarlo

1. Pega tu texto tal cual en «texto original», escribe el tono que quieres (por ejemplo «más formal», «más amable» o «firme pero educado») y a quién va dirigido.
2. Copia el prompt completo en tu IA (ChatGPT, Claude, Gemini…) y envíalo.
3. Antes de usarlo, completa lo que haya quedado entre corchetes y comprueba que las cifras, fechas y nombres siguen igual que en tu original.

## Ejemplo de resultado

Con el texto «Te pedí el informe el lunes y otra vez llega tarde. Así no se puede trabajar», el tono «más amable» y el destinatario «un compañero de trabajo»:

> Hola, [nombre]: el informe que te pedí el lunes se está retrasando y me cuesta organizar mi parte del trabajo. ¡Gracias!
>
> Qué he cambiado:
> - Saludo cercano al principio.
> - El reproche ahora explica cómo te afecta.
> - Quitado «así no se puede trabajar».
