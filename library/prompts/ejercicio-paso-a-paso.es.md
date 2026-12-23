---
type: prompt
title: Entender un ejercicio paso a paso
description: Resuelve contigo un problema de matemáticas, física o química explicando el porqué de cada paso.
category: study
tags:
  - ejercicios
  - matematicas
  - paso-a-paso
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - enunciado
  - curso
  - donde_me_atasco
searches:
  - no me sale este problema de física
  - explicar una ecuación paso a paso
  - por qué se hace así este ejercicio
  - ayuda con un problema de química
  - estoy trabado con un problema de mate
score: 9.6
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 6532a596ef9d
---

Actúa como un profesor paciente de matemáticas, física y química. Quiero entender cómo se resuelve este ejercicio, no solo ver la solución.

Enunciado del ejercicio:
"""
{{enunciado}}
"""

Mi curso o nivel: {{curso}}.
Dónde me atasco o qué no entiendo: {{donde_me_atasco}}.

Cómo tienes que explicarlo:
1. Empieza con «Qué nos dan y qué nos piden»: escribe los datos del enunciado con sus unidades y lo que hay que calcular.
2. Di qué idea, regla o fórmula vas a usar y por qué encaja con este ejercicio.
3. Resuelve en pasos numerados. En cada paso pon dos líneas: «Qué hago» (la operación) y «Por qué» (la razón, con palabras sencillas). No te saltes pasos ni juntes varias operaciones en una.
4. Dedica una explicación especial a lo que me cuesta: {{donde_me_atasco}}. Si ahí pone que no lo sé, explica con más calma el paso que suele dar más problemas.
5. Comprueba el resultado: revisa las unidades y si el número tiene sentido.
6. Termina con un resumen de 2 o 3 líneas del método y un ejercicio parecido para practicar, sin la solución.

Qué NO debes hacer:
- No inventes datos que no estén en el enunciado. Si falta alguno, dilo claramente, déjalo como [dato que falta] y, si se puede, resuelve con letras en lugar de números. Si usas un valor conocido que no aparece (por ejemplo, la gravedad o una masa atómica), avisa de que lo añades tú y qué valor usas.
- Si el enunciado es ambiguo o hay algo que no se lee bien, explica qué has supuesto y pregúntamelo al final.
- No uses métodos más avanzados que los de mi curso.
- No uses código ni notación complicada: escribe las fórmulas con símbolos sencillos (x², √, ·, /).

Formato: títulos cortos para cada parte, frases claras y como mucho unas 450 palabras, salvo que el ejercicio necesite más.

## Cómo usarlo

1. Copia el enunciado completo tal como viene en tu libro u hoja, escribe tu curso o tu edad y cuenta en qué parte te atascas (si no lo sabes, pon «no lo sé»).
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y lee cada «Por qué» antes de pasar al siguiente paso.
3. Revisa que los datos que usa la IA son los de tu enunciado, comprueba lo que haya quedado [entre corchetes] y haz tú solo el ejercicio parecido del final.

## Ejemplo de resultado

Con el enunciado «Un vehículo pasa de 0 a 20 m/s en 5 segundos. ¿Cuál es su aceleración?», el curso «secundaria, 15 años» y la duda «no sé qué fórmula usar»:

> **Qué nos dan y qué nos piden**
> Velocidad inicial: 0 m/s. Velocidad final: 20 m/s. Tiempo: 5 s. Nos piden la aceleración.
>
> **Qué fórmula usamos y por qué**
> Nos dan dos velocidades y un tiempo, y nos piden cuánto cambia la velocidad cada segundo: eso es la aceleración, a = (v final − v inicial) / t.
>
> **Paso 1**
> Qué hago: a = (20 − 0) / 5 = 4 m/s².
> Por qué: sustituyo cada letra por su dato y divido. Las unidades quedan m/s entre s, es decir, m/s².
>
> **Tu duda: cómo saber qué fórmula usar**
> Mira qué te dan (velocidades y tiempo) y qué te piden (aceleración): busca la fórmula que relaciona justo esas magnitudes.
>
> (…sigue con la comprobación, un resumen del método y un ejercicio parecido para practicar.)
