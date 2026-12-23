---
type: prompt
title: Redactar el acta de una reunión
description: Prepara un acta formal con asistentes, temas tratados, acuerdos, responsables y fechas.
category: work
tags:
  - acta
  - reuniones
  - acuerdos
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - tipo_reunion
  - datos_reunion
  - notas_reunion
searches:
  - hacer el acta de la reunión de vecinos
  - acta de la junta de la comunidad
  - plantilla de acta con acuerdos y responsables
  - me toca escribir el acta y no sé cómo
  - minuta de la junta con lo que se acordó
score: 9.3
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 240607b3ab50
---

Actúa como una persona con experiencia redactando actas formales de reuniones. Con mis notas, redacta el acta de esta reunión.

Tipo de reunión: {{tipo_reunion}}

Datos de la reunión (fecha, hora, lugar, quién preside, asistentes): {{datos_reunion}}

Mis notas (pueden estar desordenadas):
"""
{{notas_reunion}}
"""

Pasos:
1. Ordena la información con este esquema: encabezado (tipo de reunión, fecha, hora de inicio y fin, lugar), asistentes (y ausentes si constan), orden del día, desarrollo por temas, acuerdos, temas pendientes, tareas y cierre con firmas.
2. En «Desarrollo», resume cada tema en 2 a 4 frases neutras, en tercera persona y en pasado: qué se planteó y las posturas principales, sin opiniones ni adjetivos.
3. En «Acuerdos», numera cada acuerdo con una redacción clara. Si hubo votación y consta el resultado, indícalo; si no consta, no lo pongas.
4. Haz una tabla de tareas con columnas: Tarea | Responsable | Fecha límite. Si falta el responsable o la fecha, escribe [por definir].
5. Termina con espacio para la firma de quien preside y de quien redacta el acta, con [nombre] si no consta.

Qué NO debes hacer:
- No inventes nombres, cifras, importes, fechas, horas ni resultados de votaciones. Lo que falte, déjalo [entre corchetes].
- No conviertas en acuerdo algo que en las notas solo se comentó o quedó en el aire: ponlo en «Temas pendientes».
- No cites leyes ni requisitos legales.

Formato: Markdown, con títulos cortos y la tabla de tareas. Como máximo unas 600 palabras. Al final, fuera del acta, añade una lista breve «Para revisar» (máximo 5 puntos) con los datos que faltan o las dudas que debo aclarar antes de enviarla.

## Cómo usarlo

1. Escribe el tipo de reunión (junta de vecinos, reunión de equipo…), los datos que tengas (fecha, hora, lugar, quién preside, asistentes) y pega tus notas tal cual, aunque estén desordenadas.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…).
3. Antes de enviar el acta, completa lo que haya quedado entre corchetes, revisa la lista «Para revisar» y comprueba que cada acuerdo se decidió de verdad; si es una junta de comunidad, confirma con el administrador si hay algún requisito de forma.

## Ejemplo de resultado

Con el tipo «junta ordinaria de la comunidad de vecinos», los datos «12 de noviembre, 19:00, portal del edificio, preside Marta Ruiz, asisten 9 vecinos» y unas notas sobre la avería del ascensor:

> **Acuerdos**
> 1. Se aprueba solicitar tres presupuestos para la reparación del ascensor.
>
> **Temas pendientes**
> - Cambio de horario de limpieza: se comentó, pero no se votó.
>
> | Tarea | Responsable | Fecha límite |
> |---|---|---|
> | Pedir presupuestos del ascensor | Marta Ruiz | [por definir] |
