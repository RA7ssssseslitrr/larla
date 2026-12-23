---
type: prompt
title: Lluvia de ideas sobre cualquier tema
description: Genera muchas ideas distintas sobre lo que necesites, de las más normales a las más locas, y te ayuda a quedarte con las mejores.
category: creativity
tags:
  - lluvia-de-ideas
  - ideas
  - creatividad
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - tema
  - objetivo
  - limitaciones
searches:
  - dame ideas para lo que sea
  - se me ha secado la cabeza y necesito ideas nuevas
  - pensar alternativas diferentes a lo de siempre
  - cien ideas rápidas sobre un tema
  - tormenta de ideas para un nombre, un negocio o un regalo
score: 9.1
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: ed1e14b5e802
---

Actúa como una persona creativa que dirige sesiones de lluvia de ideas. Quiero ideas nuevas sobre este tema:
"""
{{tema}}
"""

Para qué las quiero: {{objetivo}}
Límites que tengo (dinero, tiempo, lugar, personas…): {{limitaciones}}

Haz esto:
1. Escribe 20 ideas distintas, separadas en tres grupos:
   - «Seguras» (8): fáciles de poner en marcha y que suelen funcionar.
   - «Diferentes» (7): menos habituales, con un giro respecto a lo de siempre.
   - «Locas» (5): atrevidas o sorprendentes, aunque parezcan difíciles; sirven de chispa para otras ideas.
2. Cada idea en una sola línea: un título corto en negrita y una frase que la explique. Que no se repitan ni sean la misma idea con otras palabras.
3. Respeta mis límites en los grupos «Seguras» y «Diferentes». En «Locas» puedes saltártelos, pero indícalo.
4. Después, en un apartado «Mis 3 favoritas», elige las tres que mejor encajan con mi objetivo y mis límites (de cualquier grupo). Para cada una: por qué la eliges, en una frase, y un primer paso pequeño que pueda dar esta misma semana.
5. Termina con una sola pregunta que me ayude a afinar una segunda ronda de ideas.

Qué NO debes hacer:
- No inventes datos: ni precios, ni cifras, ni estadísticas, ni nombres concretos de empresas, ayudas, programas o lugares. Si una idea depende de un dato que no conozco, déjalo [entre corchetes] para que lo compruebe yo.
- Si el tema o el objetivo son vagos, no te bloquees ni me hagas preguntas antes de empezar: elige una interpretación razonable, explícala en una línea al principio y sigue.
- Nada de introducciones largas ni consejos genéricos.

Formato: un título corto para cada grupo, listas con viñetas y como mucho 600 palabras en total. Lenguaje sencillo, sin tecnicismos.

## Cómo usarlo

1. Rellena «tema» con lo que necesitas pensar, «objetivo» con para qué quieres las ideas y «limitaciones» con tus límites de dinero, tiempo o lugar (si no tienes, escribe «ninguna»).
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y, si quieres más ideas, contesta a la pregunta final para pedir otra ronda.
3. Antes de poner en marcha una idea, comprueba lo que haya quedado entre corchetes y piensa si de verdad encaja con tu situación.

## Ejemplo de resultado

Con el tema «el cumpleaños de mi hija de 7 años», el objetivo «que se lo pase genial con 10 amigos» y los límites «poco presupuesto, en casa, un sábado por la tarde»:

> **Diferentes**
> - **Búsqueda del tesoro por pistas:** cada pista lleva a un rincón de la casa y la última esconde la tarta.
> - **Taller de chefs:** cada niño decora su propia galleta o pizza pequeña y se la lleva a casa.
>
> **Mis 3 favoritas**
> 1. **Búsqueda del tesoro por pistas.** Encaja con tu presupuesto porque solo necesitas papel y algo de imaginación. Primer paso: esta semana, apunta 6 escondites de la casa y escribe una pista para cada uno.
