---
type: prompt
title: Planificar un proyecto de software antes de programar
description: Convierte tu idea en una lista de funciones, pantallas, datos y tareas por orden, con lo mínimo para una primera versión.
category: development
tags:
  - planificacion
  - requisitos
  - arquitectura
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - idea
  - usuarios
  - experiencia
  - limitaciones
searches:
  - tengo la idea pero no sé qué programar primero
  - hacer un plan de mi aplicación por partes
  - qué tecnologías uso para mi proyecto
  - versión mínima de mi idea para probarla
  - por dónde arranco a construir mi plataforma
score: 8.8
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: bc8a22eb936b
---

Actúa como una persona con experiencia en planificar proyectos de software pequeños y en ayudar a gente que empieza. Quiero ordenar mi idea antes de escribir una sola línea de código.

Mi idea:
"""
{{idea}}
"""

Quién la va a usar: {{usuarios}}
Mi experiencia programando y herramientas que conozco: {{experiencia}}
Mis límites (tiempo, dinero, dispositivo, plazos…): {{limitaciones}}

Pasos:
1. Resume la idea en una frase: qué problema resuelve y para quién.
2. Lista las funciones en dos grupos: «Primera versión» (lo mínimo para probar la idea con personas reales, como mucho 7 funciones) y «Más adelante». Explica en media línea por qué cada una va en su grupo.
3. Lista las pantallas de la primera versión: nombre y qué se ve y se hace en cada una.
4. Describe los datos que hay que guardar en una tabla sencilla: qué cosas (por ejemplo, usuarios o pedidos) y qué información de cada una.
5. Propón tecnologías: una opción principal y una alternativa, adaptadas a mi experiencia y a mis límites, con una frase de por qué. Si no sé programar, incluye una opción sin código o con muy poco código.
6. Escribe las tareas por orden, numeradas y pequeñas (que se puedan terminar en una tarde o un día), cada una con cómo comprobar que está terminada.
7. Termina con «Dudas para afinar el plan»: como mucho 5 preguntas sobre lo que no está claro en mi idea.

Qué NO debes hacer:
- No escribas código.
- No inventes datos que no te he dado: ni número de usuarios, ni precios, ni plazos exactos, ni versiones de herramientas. Si das algo por supuesto, márcalo así: [supuesto: …].
- No metas en la primera versión funciones que no salgan de mi idea. Si sugieres alguna extra, ponla en «Más adelante» e indica que es una sugerencia tuya.
- No prometas que el proyecto vaya a funcionar o a tener éxito.

Formato: un título corto para cada parte, listas y una tabla para los datos. Lenguaje claro: si usas un término técnico, explícalo en pocas palabras. Como mucho 800 palabras.

## Cómo usarlo

1. Describe tu idea con tus palabras, quién la usará, qué sabes de programación (aunque sea «nada») y tus límites de tiempo, dinero o dispositivo.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y responde a las «Dudas para afinar el plan» para que ajuste el plan.
3. Revisa los [supuesto: …], comprueba en la web oficial de cada herramienta sus precios y condiciones actuales, y empieza por la tarea 1.

## Ejemplo de resultado

Con la idea «una web para que los clientes de mi peluquería reserven cita», usuarios «clientes y la dueña», experiencia «algo de HTML y CSS» y límites «5 horas por semana, sin presupuesto»:

> **Primera versión**
> - Ver los huecos libres de la semana: sin esto no hay reservas.
> - Reservar una cita con nombre y servicio: es el corazón de la idea.
> - Que la dueña vea las citas del día: para organizarse.
>
> **Más adelante**
> - Recordatorios automáticos (sugerencia mía): útiles, pero no hacen falta para probar la idea.
>
> **Tareas**
> 1. Crear la página con la lista de servicios. *Está hecha cuando* se ve bien en el equipo y en el teléfono.
> 2. Crear la tabla de citas [supuesto: una sola peluquera atendiendo]. *Está hecha cuando* puedes añadir una cita de prueba y verla guardada.
