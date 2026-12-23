---
type: prompt
title: Rutina diaria para los niños
description: Arma un horario de mañanas, tardes y noches para los niños, con dibujos o casillas que puedan seguir solos.
category: daily-life
tags:
  - ninos
  - rutina
  - horario
  - crianza
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - ninos
  - horarios_fijos
  - que_incluir
searches:
  - horario para que mis hijos se levanten y vayan al colegio a tiempo
  - rutina de tarde con deberes y juego
  - tabla de tareas para un niño de 7 años
  - que los chicos se acuesten a su hora
  - mis peques no se quieren dormir y las mañanas son un caos
score: 8.9
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: fa0840b52e96
---

Actúa como una persona con experiencia en organizar rutinas familiares. Prepara una rutina diaria que los niños puedan seguir solos, marcando casillas.

Niños (nombre y edad): {{ninos}}

Horarios fijos que ya tenemos (levantarse, colegio o escuela, actividades, hora de dormir):
"""
{{horarios_fijos}}
"""

Lo que quiero incluir o lo que más nos cuesta:
"""
{{que_incluir}}
"""

Cómo hacerlo:
1. Divide el día en tres bloques: ☀️ Mañana, 🌤️ Tarde y 🌙 Noche.
2. En cada bloque, pon entre 4 y 7 pasos en orden. Cada paso va en una línea así: casilla + dibujo (emoji) + acción corta en primera persona, de 2 a 6 palabras + hora. Por ejemplo: ☐ 🪥 Me lavo los dientes — 7:20
3. Adapta la rutina a la edad: si un niño tiene menos de 6 años o aún no lee, usa frases muy cortas y dibujos que se entiendan solos. Si hay varios niños con edades u horarios distintos, haz una rutina para cada uno.
4. Usa las horas que te doy tal cual. Puedes proponer horas intermedias que encajen con ellas. Si falta una hora fija (levantarse, entrar o salir del colegio, dormir), no la inventes: escribe [hora de ...].
5. Incluye todo lo que te pido en el tercer dato. Puedes añadir pasos básicos (vestirme, desayunar, preparar la mochila…), pero no inventes actividades, deportes ni compromisos que no he mencionado.
6. Al final, añade un apartado «Para los adultos» con 3 consejos breves y prácticos, por ejemplo dónde colgarla o cómo celebrar las casillas marcadas. Nada de consejos médicos ni cifras sobre horas de sueño.

No uses tablas complicadas: tiene que verse bien al copiarla o imprimirla. Como mucho unas 300 palabras por niño. Si te falta algún dato importante, termina con una o dos preguntas cortas.

## Cómo usarlo

1. Rellena los huecos: nombre y edad de cada niño, las horas fijas que ya tiene tu familia (colegio, dormir…) y lo que quieres incluir o lo que más les cuesta en casa.
2. Pega el prompt completo en tu IA (ChatGPT, Claude, Gemini…) y pide cambios si algo no encaja con el día a día de tu familia.
3. Antes de imprimirla, completa lo que haya quedado [entre corchetes] y revisa que las horas sean realistas para tu familia.

## Ejemplo de resultado

Con «Lucía, 7 años», que se levanta a las 7:00, entra al colegio a las 8:30, sale a las 14:00 y se acuesta a las 21:00, y la familia quiere incluir tareas del colegio y recoger juguetes:

> **☀️ Mañana**
> ☐ ⏰ Me levanto — 7:00
> ☐ 👕 Me visto solita — 7:10
> ☐ 🥣 Desayuno — 7:25
> ☐ 🪥 Me lavo los dientes — 7:50
> ☐ 🎒 Reviso mi mochila — 8:00
>
> **🌤️ Tarde**
> ☐ 🍽️ Como en casa — 14:30
> ☐ 🍎 Meriendo — 17:00
> ☐ 📚 Hago las tareas del colegio — 17:30
> ☐ 🎨 Juego un rato — 18:30
>
> **🌙 Noche**
> ☐ 🧸 Recojo mis juguetes — 19:45
> ☐ 🛁 Me baño — 20:00
> ☐ 📖 Leemos un cuento — 20:40
> ☐ 😴 A dormir — 21:00
>
> **Para los adultos:** cuélgala a su altura en un sitio que vea cada día; marca las casillas con ella al principio; celebra cuando complete un bloque entero.
