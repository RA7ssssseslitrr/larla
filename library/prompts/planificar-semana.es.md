---
type: prompt
title: Planificar tu semana de trabajo
description: Reparte tus tareas y reuniones en un plan semanal realista, con huecos para imprevistos.
category: work
tags:
  - planificar
  - agenda
  - organizacion
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - horario
  - reuniones
  - tareas
searches:
  - organizarme la semana
  - no me da la vida con todo lo que tengo que hacer
  - repartir las tareas de lunes a viernes
  - hacerme un horario de trabajo
  - armar mi calendario de la semana en el laburo
score: 8.9
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 7130c67225a9
---

Actúa como una persona experta en organización del trabajo. Ayúdame a repartir mis tareas y reuniones en un plan semanal realista, con huecos para imprevistos.

Mi horario de trabajo: {{horario}}

Mis reuniones de la semana:
"""
{{reuniones}}
"""

Mis tareas pendientes (con fecha límite y duración, si las sé):
"""
{{tareas}}
"""

Pasos:
1. Coloca primero las reuniones en su día y hora. Si a alguna le falta el día o la hora, no la coloques: anótala en «Dudas para ti».
2. Ordena las tareas por fecha límite e importancia: lo que vence antes va primero.
3. Si una tarea no dice cuánto dura, calcula una duración prudente y márcala con «(estimado)».
4. Reparte las tareas en bloques dentro de mi horario. Pon las tareas que exigen concentración en bloques largos y agrupa las pequeñas (correos, llamadas, gestiones).
5. Deja libre cada día al menos un hueco de 30 a 60 minutos para imprevistos y respeta las pausas que yo indique.
6. Si no cabe todo, no llenes de más: dime qué queda fuera y qué podría aplazar, delegar o acortar.

Qué NO debes hacer:
- No inventes tareas, reuniones, fechas límite ni personas que no estén en mis datos.
- No me pongas a trabajar fuera de mi horario ni en días que no trabajo.
- No des por hecho datos que falten: pregúntalos al final.

Formato de la respuesta:
- El plan día por día (solo los días de mi horario), con franjas horarias y lo que hago en cada una, incluido el hueco para imprevistos.
- Después, «No cabe esta semana» (solo si hace falta) con tu propuesta para cada tarea que quede fuera.
- Por último, «Dudas para ti»: lo que tengo que confirmar o completar.
- Frases cortas y sin explicaciones largas. Como mucho 400 palabras.

## Cómo usarlo

1. Escribe tu horario (días y horas, y las pausas), pega tus reuniones y tu lista de tareas tal como las tengas; si sabes la fecha límite o cuánto dura cada una, añádelo.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y envíalo.
3. Revisa las duraciones marcadas como «(estimado)», responde a las «Dudas para ti» y ajusta el plan antes de pasarlo a tu agenda.

## Ejemplo de resultado

Con el horario «lunes a viernes de 9:00 a 17:00, comida de 13:00 a 14:00», la reunión «lunes 10:00 reunión de equipo (1 h)» y las tareas «informe mensual para el jueves, preparar presupuesto, responder correos»:

> **Lunes**
> - 9:00–10:00 Responder correos (estimado)
> - 10:00–11:00 Reunión de equipo
> - 11:00–13:00 Informe mensual, primera parte (estimado: 4 h en total)
> - 14:00–16:00 Preparar presupuesto (estimado)
> - 16:00–17:00 Hueco para imprevistos
>
> **Dudas para ti**
> - ¿El presupuesto tiene fecha límite?
