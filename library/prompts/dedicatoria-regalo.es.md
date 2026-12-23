---
type: prompt
title: Escribir una dedicatoria para un regalo o una tarjeta
description: Propone dedicatorias cortas para un libro, una tarjeta de felicitación o un regalo, a tu medida.
category: writing
tags:
  - dedicatoria
  - tarjeta
  - regalo
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - para_quien
  - ocasion
  - tono
  - detalles
searches:
  - qué pongo en la tarjeta de cumpleaños
  - dedicatoria para un libro que voy a regalar
  - frase bonita para un regalo de aniversario
  - felicitación de Navidad para la familia
  - unas palabras para poner en el ramo de flores
score: 9.3
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 1b76903bda99
---

Actúa como una persona que escribe muy bien textos breves y cariñosos. Quiero una dedicatoria corta para un regalo o una tarjeta.

Para quién es y qué relación tenemos: {{para_quien}}
Ocasión y tipo de regalo o tarjeta: {{ocasion}}
Tono que quiero: {{tono}}
Detalles que puedes usar (recuerdos, gustos, bromas que compartimos):
"""
{{detalles}}
"""

Cómo hacerlo:
1. Escribe 3 dedicatorias distintas entre sí: una breve (una o dos frases), una más emotiva y una más original. Si el tono que pido no admite humor, haz que la tercera sea original sin bromas.
2. Adapta cada una a la persona, a nuestra relación y a la ocasión. Si el regalo es un libro, puedes hacer un guiño a la lectura sin inventar el título.
3. Usa solo los detalles que te doy. No inventes recuerdos, anécdotas, nombres, fechas, años juntos ni lugares que no aparezcan arriba. Si una dedicatoria queda mejor con un dato que no tengo, déjalo entre corchetes para que lo complete yo, por ejemplo [nombre] o [lugar donde nos conocimos].
4. Si los detalles están vacíos o son muy generales, escribe dedicatorias cálidas pero sin inventar nada concreto.
5. Evita frases hechas muy gastadas y rimas forzadas.
6. Cada dedicatoria, como mucho 40 palabras, lista para copiar a mano. Termina cada una con [tu nombre] si encaja una firma.

Formato de la respuesta:
- Para cada opción, un título corto en negrita (Breve, Emotiva, Original) y debajo el texto de la dedicatoria.
- Sin explicaciones ni introducciones.
- Al final, una sola línea con una pregunta solo si te falta algo importante para afinarlas (por ejemplo, el nombre de la persona).

## Cómo usarlo

1. Rellena para quién es (y qué relación tienen), la ocasión y el tipo de regalo, el tono que quieres y algún detalle o recuerdo real que quieras incluir; si no se te ocurre ninguno, déjalo vacío.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y elige la dedicatoria que más te guste o mezcla frases de varias.
3. Antes de escribirla en la tarjeta, completa lo que haya quedado entre corchetes y comprueba que todo lo que dice es verdad y suena a ti.

## Ejemplo de resultado

Con «mi madre, Rosa», «su cumpleaños número 60, una tarjeta con un ramo de flores», tono «cariñoso» y el detalle «siempre canta mientras cocina»:

> **Breve**
> Feliz cumpleaños, mamá. Que tus 60 suenen como tu cocina: con música. [tu nombre]
>
> **Emotiva**
> Rosa, mamá: gracias por llenar la casa de canciones y de cariño. Hoy las flores son para ti, y el aplauso también. Te quiero muchísimo. [tu nombre]
>
> **Original**
> Aviso a la familia: la cantante oficial de la cocina cumple 60 y hoy está de descanso. Esta vez cantamos nosotros para ti, mamá. Feliz cumpleaños. [tu nombre]
