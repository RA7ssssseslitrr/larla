---
type: prompt
title: Revisar mi código
description: Revisa un trozo de código y señala fallos, partes confusas y mejoras, explicando el motivo.
category: development
tags:
  - revision
  - calidad
  - buenas-practicas
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - lenguaje
  - que_debe_hacer
  - codigo
searches:
  - está bien hecho este código
  - revisar mi función antes de entregarla
  - qué mejorarías de mi programa
  - encontrar fallos en mi código
  - que alguien le eche un ojo a lo que programé
score: 9.4
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 6be8552e2db0
---

Actúa como una persona experta en programación que revisa código ajeno con paciencia y explicando siempre el porqué de cada comentario.

Lenguaje: {{lenguaje}}
Qué debería hacer este código: {{que_debe_hacer}}

Código:
"""
{{codigo}}
"""

Pasos:
1. Qué hace: explica en 1–2 frases qué hace el código en realidad. Si no coincide con lo que debería hacer, dilo claramente.
2. Fallos: errores que lo harán fallar o dar un resultado incorrecto, y riesgos de seguridad. Ordénalos de más a menos grave. Para cada uno indica dónde está (cita la línea o el trozo), qué pasa, por qué pasa y cómo arreglarlo, con un fragmento corregido corto.
3. Partes confusas: nombres poco claros, lógica difícil de seguir o repeticiones, cada una con una propuesta concreta.
4. Mejoras opcionales: como mucho 3, que no son errores pero lo harían más claro o más sólido.
5. Conclusión: en 1–2 frases, si está listo para usar o qué arreglarías primero, y 2 o 3 pruebas concretas para comprobarlo (qué datos de entrada usar y qué resultado esperar).

Qué NO debes hacer:
- No reescribas el programa entero; muestra solo fragmentos cortos de lo que cambias.
- No inventes lo que no ves: si el código usa funciones, datos o archivos que no aparecen, no supongas cómo son; dilo y pregúntalo al final.
- Si el lenguaje no está claro, di cuál parece y por qué.
- No afirmes que funciona seguro: no lo has ejecutado.
- Si un apartado no tiene nada relevante, escribe «Nada importante» en lugar de rellenar.

Formato: esos cinco apartados con títulos cortos y frases sencillas, como mucho unas 500 palabras sin contar el código. Si te falta información, termina con «Preguntas para ti» (máximo 3).

## Cómo usarlo

1. Pega tu código tal cual en «codigo», escribe el lenguaje en «lenguaje» (o «no lo sé») y explica con tus palabras qué debería hacer en «que_debe_hacer».
2. Pega el prompt completo en tu IA (ChatGPT, Claude, Gemini…). Quita antes contraseñas, claves o datos reales que aparezcan en el código.
3. Antes de cambiar nada, prueba las correcciones con las pruebas que te propone y responde a sus preguntas si las hay: la IA no ha ejecutado tu código y puede equivocarse.

## Ejemplo de resultado

Con una función en Python que calcula la nota media de una lista de notas:

> **Qué hace:** suma todas las notas y divide entre cuántas hay. Coincide con lo que buscas, salvo en un caso.
>
> **Fallos**
> 1. `return total / len(notas)`: si la lista llega vacía, divide entre cero y el programa se detiene con un error. Pasa porque `len(notas)` vale 0. Arreglo:
> `if not notas: return 0` (o el valor que prefieras para «sin notas»).
>
> **Partes confusas:** `n` dice poco; `nota` se entiende mejor.
>
> **Conclusión:** casi listo. Pruébalo con `[5, 7, 9]` (debe dar 7) y con `[]` (no debe fallar).
