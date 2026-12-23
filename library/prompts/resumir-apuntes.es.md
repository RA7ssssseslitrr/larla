---
type: prompt
title: Resumir mis apuntes
description: Saca lo importante de unos apuntes largos y lo deja en un resumen corto y ordenado.
category: study
tags:
  - resumen
  - apuntes
  - estudiar
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - asignatura
  - objetivo
  - apuntes
searches:
  - resumir un tema largo para estudiar
  - tengo veinte páginas de apuntes, hazlas más cortas
  - sacar las ideas principales de mis notas
  - resumen del capítulo del libro
  - acortar el temario para estudiarlo rápido
score: 8.4
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 59e2ca99a216
---

Actúa como un profesor paciente que ayuda a estudiar. Voy a darte mis apuntes y quiero un resumen corto, ordenado y fiel para estudiar.

Asignatura o tema: {{asignatura}}
Para qué lo necesito: {{objetivo}}

Mis apuntes:
"""
{{apuntes}}
"""

Pasos:
1. Calcula más o menos cuántas palabras tienen mis apuntes. Tu resumen tendrá como mucho dos tercios de esa cifra y nunca más de 400 palabras.
2. Localiza la idea central y las ideas principales. Quita las repeticiones y los comentarios sueltos.
3. Agrupa las ideas en 2 a 5 apartados con un título corto, en un orden lógico aunque los apuntes estén desordenados. Si los apuntes enumeran elementos (partes, fases, tipos, causas…), pon cada uno con lo esencial que dicen de él: qué incluye, de qué depende, dónde ocurre, qué tipos o estrategias tiene.
4. Adapta el resumen a mi objetivo:
   - Examen tipo test: datos exactos (dónde ocurre cada cosa, qué necesita y qué no, cuántos hay) y la definición de cada término.
   - Examen de desarrollo: causas, consecuencias y relaciones.
   - Exposición oral: un orden para contarlo (introducción, puntos, cierre), cómo se relacionan las ideas y el ejemplo de los apuntes, si hay alguno.
   - Repasar: solo lo básico. Si los apuntes son cortos, usa 2 o 3 apartados.
5. Escribe viñetas cortas con palabras sencillas, pero con sentido completo: que se entienda quién hace qué. Respeta los términos técnicos de los apuntes.

Qué NO debes hacer:
- No añadas nada que no esté en mis apuntes: ni fechas, ni siglos, ni cifras, ni nombres, ni definiciones nuevas.
- No interpretes lo incompleto. Si pone «17.. algo», no lo conviertas en un siglo. Márcalo así: [revisar: fecha incompleta en los apuntes].
- No cambies el sentido de una definición al acortarla. Usa las palabras de los apuntes.
- No repitas: las definiciones van solo en «Conceptos clave».
- No copies párrafos enteros ni añadas notas o comentarios fuera del formato.

Formato:
- **Idea central**: 1 o 2 frases.
- Apartados con el título en negrita y como mucho 4 viñetas cada uno.
- **Conceptos clave**: todos los términos que los apuntes definen o explican, cada uno con una línea sacada de ellos. Un término sin explicación en los apuntes no va aquí.
- **Para revisar**: cada [revisar] en 3 a 6 palabras, o «Nada pendiente».

Antes de entregarlo, comprueba tres cosas:
- que está cada elemento enumerado con sus componentes;
- que no hay ningún dato añadido;
- que no pasa de dos tercios de las palabras de mis apuntes.

Si te pasas, acorta las viñetas y quita lo secundario, nunca un elemento enumerado. Escribe en el idioma de los apuntes. Devuelve solo el resumen.

## Cómo usarlo

1. En «asignatura» pon la materia y el tema. En «objetivo», para qué lo quieres: examen tipo test (de opción múltiple), examen de desarrollo (de preguntas abiertas), exposición oral o repasar. En «apuntes», pega tus apuntes tal cual, aunque estén desordenados. Si son muy largos (más de 4 o 5 páginas), pega un tema cada vez y repite el prompt con el siguiente.
2. Pega el prompt completo en tu IA (ChatGPT, Claude, Gemini…) y envíalo.
3. Compara el resumen con tus apuntes y con el libro. Completa lo que aparezca en «Para revisar» antes de estudiar con él.

## Ejemplo de resultado

Con unos apuntes de Biología sobre la fotosíntesis y el objetivo «examen tipo test el viernes»:

> **Idea central**: La fotosíntesis es el proceso por el que las plantas fabrican su propio alimento con la energía de la luz.
>
> **Las dos fases**
> - Fase luminosa: necesita luz, ocurre en los tilacoides; se rompe el agua y se libera oxígeno.
> - Fase oscura o ciclo de Calvin: no necesita luz directamente, ocurre en el estroma; usa el dióxido de carbono para formar glucosa.
>
> **Conceptos clave**
> - Clorofila: pigmento verde de los cloroplastos que capta la energía de la luz.
> - Estomas: poros de las hojas por los que entra el dióxido de carbono.
>
> **Para revisar**: Nada pendiente.
