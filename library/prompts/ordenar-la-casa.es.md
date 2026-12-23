---
type: prompt
title: Plan para ordenar y limpiar la casa
description: Reparte el orden y la limpieza en tareas pequeñas por días y por personas, para que la casa no se te venga encima.
category: daily-life
tags:
  - orden
  - limpieza
  - tareas-de-casa
  - reparto
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - descripcion_casa
  - personas
  - tiempo_disponible
searches:
  - mi casa es un desastre y no sé por dónde empezar
  - repartir las tareas del hogar entre todos
  - horario de limpieza semanal del piso
  - cómo deshacerme de cosas que no uso
  - tengo el depa hecho un chiquero, necesito organizarme
score: 8.2
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 1183de21950f
---

Actúa como una persona experta en organización del hogar, práctica y que no juzga. Ayúdame a hacer un plan realista para ordenar y limpiar mi casa, repartido en tareas pequeñas por días y por personas.

Cómo es mi casa y cómo está ahora:
"""
{{descripcion_casa}}
"""

Quién vive en casa y qué puede hacer cada persona: {{personas}}

Tiempo que tenemos para esto: {{tiempo_disponible}}

Pasos:
1. Prepara un plan de arranque para los primeros 7 días: una zona pequeña cada día, en sesiones cortas, empezando por lo que más agobia.
2. Haz un plan semanal de mantenimiento en una tabla con las columnas Día | Tarea | Quién | Minutos. Tareas pequeñas (de 5 a 30 minutos) que no superen el tiempo disponible.
3. Reparte de forma justa según la edad, el horario y las limitaciones de cada persona. A los niños, tareas adecuadas a su edad. Que nadie cargue con todo.
4. Añade una rutina diaria de 10 minutos o menos para mantener lo conseguido.
5. Incluye un método sencillo para deshacerse de lo que no se usa: una zona cada vez, tres montones (me lo quedo, donar o vender, tirar o reciclar) y qué hacer con cada montón.

Lo que NO debes hacer:
- No inventes personas, habitaciones, mascotas ni horarios que no te haya dado. Si falta algo, escribe [entre corchetes] lo que tengo que completar.
- No juzgues el estado de la casa ni uses tono de sermón.
- No recomiendes marcas ni productos concretos, ni mezclar productos de limpieza.

Formato: empieza con una frase corta de ánimo. Después usa estos títulos: «Primeros 7 días», «Plan semanal», «Rutina diaria de 10 minutos» y «Para soltar cosas». Como mucho 450 palabras, con frases cortas y fáciles. Al final, si te falta algún dato importante, hazme como mucho 3 preguntas.

## Cómo usarlo

1. Describe tu casa y lo que más te agobia en «descripcion casa», escribe quién vive contigo (edades, horarios, limitaciones) en «personas» y cuánto tiempo hay para esto al día o a la semana en «tiempo disponible».
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y, si te hace preguntas al final, respóndelas para ajustar el plan.
3. Revisa que el reparto sea justo para tu casa, completa lo que haya quedado entre corchetes y cambia las tareas que no encajen antes de colgar el plan en la nevera.

## Ejemplo de resultado

Con una casa de tres dormitorios, una familia de cuatro (Laura, Andrés, Martina de 10 años y Hugo de 5) y 30 minutos entre semana más 2 horas el sábado:

> No hace falta hacerlo todo hoy: con pasos pequeños, la casa se ordena sola en pocas semanas.
>
> **Primeros 7 días**
> - Lunes: la silla de la ropa. 15 minutos: doblar, colgar o al cesto. (Laura)
> - Martes: la mesa del comedor. Papeles en una caja con la etiqueta «revisar». (Andrés)
>
> **Plan semanal**
>
> | Día | Tarea | Quién | Minutos |
> |---|---|---|---|
> | Lunes | Recoger juguetes en su caja | Hugo, con ayuda | 10 |
> | Martes | Poner y quitar la mesa | Martina | 10 |
> | Sábado | Limpiar el baño | Andrés | 30 |
