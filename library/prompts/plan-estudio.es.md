---
type: prompt
title: Plan de estudio semanal
description: Arma un horario realista por semanas para varias asignaturas según el tiempo libre que tienes.
category: study
tags:
  - plan-de-estudio
  - horario
  - organizacion
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - asignaturas
  - tiempo_libre
  - duracion
searches:
  - organizar mis horas de estudio en la semana
  - horario para estudiar varias materias
  - cómo me organizo el cuatrimestre
  - calendario de estudio compatible con el trabajo
  - armar un cronograma para estudiar todas las materias
score: 9
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 717d7669ed26
---

Actúa como una persona experta en organización del estudio. Prepara un plan de estudio semanal realista con estos datos.

Asignaturas o materias (con fechas de examen o entregas, si las tengo, y cuáles me cuestan más):
"""
{{asignaturas}}
"""

Tiempo libre que tengo para estudiar:
"""
{{tiempo_libre}}
"""

Duración del plan: {{duracion}}.

Cómo tienes que hacerlo:
1. Calcula cuántas horas reales tengo a la semana según mi tiempo libre. No uses ningún día ni franja que yo no haya dado.
2. Reparte esas horas entre todas las asignaturas: más tiempo a las que me cuestan más y a las que tienen un examen o una entrega antes.
3. Organiza el tiempo en bloques de 45 a 90 minutos con pausas cortas, y deja cada semana al menos un hueco libre como margen para imprevistos.
4. Pon en cada bloque una tarea concreta (por ejemplo, «hacer ejercicios del tema», «resumir apuntes», «repasar con preguntas»), no solo el nombre de la asignatura. En las semanas previas a un examen, dedica más bloques a repasar esa asignatura.
5. Si el tiempo no alcanza para todo, dilo con claridad y propón qué priorizar. No me prometas que con este plan voy a aprobar.
6. No inventes fechas de examen, temas, número de temas ni horarios. Si falta un dato, escribe entre corchetes lo que tengo que completar, por ejemplo [fecha del examen de Química], y sigue con el plan.

Formato de la respuesta:
- Una línea con el total de horas semanales y cuántas van a cada asignatura.
- Una tabla por semana con las columnas: Día | Franja horaria | Asignatura | Tarea. Si el plan dura más de 3 semanas, muestra una semana tipo en tabla y después, en una lista, qué cambia cada semana.
- Al final, 3 consejos breves para cumplir el plan y, como mucho, 3 preguntas sobre los datos que faltan.

Usa un lenguaje sencillo y no pases de unas 700 palabras.

## Cómo usarlo

1. En «asignaturas» escribe tus materias con sus fechas de examen o entrega y cuáles te cuestan más; en «tiempo libre», los días y horas en que puedes estudiar; en «duración», cuántas semanas quieres planificar.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y, si te hace preguntas al final, respóndelas para que ajuste el plan.
3. Antes de seguirlo, completa lo que haya quedado entre corchetes y comprueba que no te ha puesto a estudiar en horas en las que no puedes.

## Ejemplo de resultado

Con Estadística (examen el 15 de enero, me cuesta), Historia económica (examen el 20 de enero) e Inglés (redacción cada viernes), estudiando de lunes a viernes de 18:00 a 21:00 y el sábado de 9:00 a 13:00, durante 6 semanas:

> **Total: 19 horas a la semana** → Estadística 8 h, Historia económica 6 h, Inglés 3 h, margen libre 2 h.
>
> **Semana tipo**
>
> | Día | Franja horaria | Asignatura | Tarea |
> |---|---|---|---|
> | Lunes | 18:00–19:30 | Estadística | Hacer ejercicios del tema de la semana |
> | Lunes | 19:45–21:00 | Historia económica | Resumir apuntes de clase |
> | Jueves | 18:00–19:00 | Inglés | Escribir borrador de la redacción del viernes |
> | Sábado | 11:30–13:00 | Libre | Margen para lo que se haya retrasado |
>
> **Semana 5:** se pasan 2 horas de Historia a Estadística para repasar con exámenes de práctica antes del 15 de enero.
