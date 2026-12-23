---
type: prompt
title: Repaso intensivo para un examen cercano
description: Decide qué estudiar primero y cómo repartir los días que quedan hasta el examen.
category: study
tags:
  - examenes
  - repaso
  - prioridades
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - asignatura_y_examen
  - tiempo_disponible
  - temas
searches:
  - tengo examen en tres días y no he empezado
  - qué estudio primero si me queda poco tiempo
  - examen mañana, ayuda
  - organizar el repaso de la última semana
  - mañana tengo parcial y no estudié nada
score: 8.8
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 9407d93b6858
---

Actúa como un profesor con experiencia ayudando a estudiantes a preparar exámenes con poco tiempo. Quiero un plan de repaso realista para el tiempo que me queda.

Asignatura y tipo de examen: {{asignatura_y_examen}}
Tiempo que me queda: {{tiempo_disponible}}

Temas que entran y cómo los llevo:
"""
{{temas}}
"""

Pasos:
1. Ordena los temas por prioridad cruzando dos cosas: lo que más pesa o más suele salir en el examen (según lo que yo te cuente) y lo que peor llevo. Lo importante y flojo va primero. Explica en una frase por qué cada tema va en ese lugar.
2. Reparte el tiempo que tengo en bloques por día (o por horas si el examen es mañana). No uses más tiempo del que te he dado y deja descansos cortos.
3. En cada bloque di qué hacer de forma activa: ejercicios o preguntas de práctica, explicarlo en voz alta, hacer un esquema de memoria y comprobarlo después. Releer, solo como último recurso.
4. Deja el último bloque antes del examen para un repaso general ligero y recuérdame dormir bien la noche anterior.
5. Si el tiempo no da para todo, dilo con claridad y dime qué temas repasar solo por encima.

Qué NO debes hacer:
- No inventes temas, apartados, fechas ni cuánto cuenta cada tema en el examen. Si no sé cuánto pesa algo, escribe [comprobar con el profesor o el temario].
- No me des un plan imposible de cumplir ni consejos generales de relleno.

Formato: primero la lista de temas por orden de prioridad; después el plan con «Día 1», «Día 2»… (o franjas horarias si es para hoy), en listas cortas. Como mucho 350 palabras, con lenguaje sencillo. Si te falta un dato importante, haz el plan con lo que tienes y termina con 2 preguntas como máximo.

## Cómo usarlo

1. En «asignatura y examen» pon la materia y cómo es el examen (test, problemas, desarrollo…); en «tiempo disponible», cuántos días y horas al día tienes; en «temas», la lista de temas y cómo llevas cada uno.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y responde a las preguntas que te haga al final si te falta algún dato.
3. Antes de seguir el plan, comprueba con tu temario o tu profesor lo que haya quedado entre corchetes y ajusta los horarios a tu día real.

## Ejemplo de resultado

Con «Biología, examen tipo test y dos preguntas cortas», «3 días, unas 3 horas al día» y los temas célula (bien), genética (mal) y ecosistemas (regular):

> **Prioridad**
> 1. Genética: la llevas mal y suele dar para preguntas cortas [comprobar con el profesor o el temario].
> 2. Ecosistemas: regular; con práctica sube rápido.
> 3. Célula: ya la dominas, solo repaso.
>
> **Día 1**
> - 1,5 h: genética, haz 10 ejercicios de cruces y corrige los fallos.
> - Descanso de 10 minutos.
> - 1,5 h: genética, explica en voz alta las leyes sin mirar los apuntes.
