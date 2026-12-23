---
type: prompt
title: Acortar un texto sin perder lo importante
description: Deja tu texto en la extensión que necesitas y conserva solo lo esencial.
category: writing
tags:
  - acortar
  - resumir
  - concision
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - texto
  - extension
  - lo_imprescindible
searches:
  - mi texto es demasiado largo
  - dejarlo en menos palabras
  - recortar un escrito a la mitad
  - tengo un límite de caracteres y me paso
  - condensar mi escrito, me quedó kilométrico
score: 9.5
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: d009d0a00c7b
---

Actúa como una persona editora con experiencia en textos claros y breves. Tu tarea es acortar el texto que te paso sin perder lo importante.

Texto original:
"""
{{texto}}
"""

Extensión que necesito: {{extension}} (puede ser un número de palabras, un número de caracteres o una proporción, como «la mitad»).

Lo que no puede faltar: {{lo_imprescindible}}

Pasos:
1. Lee el texto y localiza la idea principal y los datos clave: cifras, fechas, horas, nombres, lugares y lo que se pide al lector.
2. Quita repeticiones, rodeos, frases de relleno y detalles secundarios.
3. Mantén siempre lo que te indico como imprescindible, la idea principal y el tono del original (si es formal, sigue formal; si es cercano, sigue cercano).
4. Reescribe con frases cortas hasta llegar a la extensión pedida. Si no te indico nada claro sobre la extensión o sobre lo imprescindible, elige lo más razonable y dilo en la nota final.

Qué no debes hacer:
- No añadas ideas, datos, cifras, monedas, fechas ni nombres que no estén en el original. Si algo queda incompleto, déjalo como en el original o escribe entre corchetes lo que tengo que completar, por ejemplo [moneda].
- No cambies el sentido de ninguna frase ni modifiques ninguna cifra.
- No pases de la extensión pedida. Si es imposible llegar sin perder algo imprescindible, entrega la versión más corta posible y explica por qué.

Formato de la respuesta:
1. El texto acortado, listo para copiar, sin comentarios dentro.
2. Una línea con la extensión aproximada del original y de la nueva versión (en palabras o en caracteres, según lo que te pedí).
3. Como mucho 3 viñetas cortas con lo que has quitado, para que pueda recuperar algo si lo echo de menos.

## Cómo usarlo

1. Pega tu texto completo en «texto», escribe en «extension» cuánto tiene que ocupar (por ejemplo «100 palabras», «280 caracteres» o «la mitad») y en «lo imprescindible» lo que no puede desaparecer.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y envíalo.
3. Antes de usarlo, comprueba que las cifras, fechas y nombres son los del original, completa lo que haya quedado entre corchetes y cuenta tú las palabras o caracteres si el límite es estricto.

## Ejemplo de resultado

Con un correo de unas 210 palabras que convoca una reunión de vecinos, la extensión «unas 80 palabras» y lo imprescindible «la fecha, la hora, el lugar y que se puede delegar el voto»:

> Hola, vecinos: la puerta del garaje sigue fallando y ya es un problema para todos. La junta convoca una reunión extraordinaria el jueves 12 de marzo a las 19:30 en el local de la planta baja. Votaremos entre los dos presupuestos de reparación (1.200 y 1.850). Necesitamos que venga el mayor número posible de personas; si no, habrá que repetir la reunión. Si no pueden venir, pueden delegar su voto en otro vecino. Gracias. Marta, de la junta.
>
> Extensión: unas 210 palabras → unas 75 palabras.
>
> - Quitado: la explicación de los fallos del mando y las quejas en el grupo.
> - Quitado: la despedida larga.
